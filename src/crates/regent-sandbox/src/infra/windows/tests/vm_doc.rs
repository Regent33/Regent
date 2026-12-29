use super::*;
use serde_json::Value;
use std::path::PathBuf;

fn spec() -> VmSpec {
    VmSpec {
        workspace: PathBuf::from(r"C:\code\app"),
        memory_mb: 768,
        cpus: 3,
        workspace_read_only: false,
    }
}

fn boot() -> Boot<'static> {
    Boot {
        scratch: Path::new(r"C:\h\sandbox\vm\scratch-test.vhdx"),
        initialize: false,
        kernel: Path::new(r"C:\h\sandbox\vm\image\kernel"),
        initrd: Path::new(r"C:\h\sandbox\vm\image\initrd.img"),
        console_pipe: r"\\.\pipe\regent-vm-1",
        user_sid: "S-1-5-21-1-2-3-1001",
    }
}

/// Every object key in the document, at any depth.
fn keys(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => m.iter().for_each(|(k, v)| {
            out.push(k.clone());
            keys(v, out);
        }),
        Value::Array(a) => a.iter().for_each(|v| keys(v, out)),
        _ => {}
    }
}

/// Every string value in the document, at any depth.
fn strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => m.values().for_each(|v| strings(v, out)),
        Value::Array(a) => a.iter().for_each(|v| strings(v, out)),
        Value::String(s) => out.push(s.clone()),
        _ => {}
    }
}

#[test]
fn hcs_doc_has_no_network_adapters() {
    let doc = system_doc(&spec(), &boot());
    let mut all = Vec::new();
    keys(&doc, &mut all);
    let net: Vec<_> = all.iter().filter(|k| k.contains("Network")).collect();
    assert!(net.is_empty(), "{net:?}");
    // The guest's one channel out is the hvsocket service for vsock 5000.
    let table = &doc["VirtualMachine"]["Devices"]["HvSocket"]["HvSocketConfig"]["ServiceTable"];
    let services: Vec<_> = table.as_object().unwrap().keys().collect();
    assert_eq!(services, ["00001388-facb-11e6-bd58-64006a7986d3"]);
    let sd = "D:P(A;;FA;;;SY)(A;;FA;;;S-1-5-21-1-2-3-1001)";
    for k in ["BindSecurityDescriptor", "ConnectSecurityDescriptor"] {
        assert_eq!(table[services[0]][k], sd);
    }
    assert_eq!(table[services[0]]["AllowWildcardBinds"], false);
}

#[test]
fn only_workspace_is_shared_and_scratch_is_a_separate_disk() {
    let mut spec = spec();
    spec.workspace_read_only = true;
    let mut boot = boot();
    boot.initialize = true;
    let doc = system_doc(&spec, &boot);
    let vm = &doc["VirtualMachine"];
    let devices = &vm["Devices"];
    let mut names: Vec<_> = devices
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    names.sort();
    assert_eq!(names, ["ComPorts", "HvSocket", "Plan9", "Scsi"]);
    assert_eq!(devices["Scsi"].as_object().unwrap().len(), 1);
    assert_eq!(
        devices["Scsi"]["RegentScratch"]["Attachments"]
            .as_object()
            .unwrap()
            .len(),
        1
    );
    let shares = devices["Plan9"]["Shares"].as_array().unwrap();
    assert_eq!(shares.len(), 1);
    assert_eq!(shares[0]["Name"], "work");
    assert_eq!(shares[0]["Path"], spec.workspace.display().to_string());
    assert_eq!(shares[0]["AccessName"], "work");
    assert_eq!(shares[0]["Port"], 564);
    assert_eq!(shares[0]["Flags"], 1);
    let disk = &devices["Scsi"]["RegentScratch"]["Attachments"]["0"];
    assert_eq!(disk["Type"], "VirtualDisk");
    assert_eq!(disk["Path"], boot.scratch.display().to_string());
    assert_eq!(disk["ReadOnly"], false);
    assert_eq!(
        vm["Chipset"]["LinuxKernelDirect"]["KernelCmdLine"],
        format!("{KERNEL_CMDLINE} regent.scratch=new")
    );
    let mut all = Vec::new();
    strings(&doc, &mut all);
    let mut paths: Vec<_> = all.iter().filter(|s| s.contains(r":\")).collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            r"C:\code\app",
            r"C:\h\sandbox\vm\image\initrd.img",
            r"C:\h\sandbox\vm\image\kernel",
            r"C:\h\sandbox\vm\scratch-test.vhdx"
        ]
    );
}

#[test]
fn the_vm_dies_with_its_last_handle_and_takes_the_spec_size() {
    let doc = system_doc(&spec(), &boot());
    assert_eq!(doc["Owner"], OWNER);
    assert_eq!(doc["SchemaVersion"]["Major"], 2);
    assert_eq!(doc["ShouldTerminateOnLastHandleClosed"], true);
    let vm = &doc["VirtualMachine"];
    assert_eq!(vm["StopOnReset"], true);
    assert_eq!(vm["ComputeTopology"]["Memory"]["SizeInMB"], 768);
    assert_eq!(vm["ComputeTopology"]["Processor"]["Count"], 3);
    let direct = &vm["Chipset"]["LinuxKernelDirect"];
    assert_eq!(direct["KernelCmdLine"], KERNEL_CMDLINE);
    assert_eq!(
        vm["Devices"]["ComPorts"]["0"]["NamedPipe"],
        r"\\.\pipe\regent-vm-1"
    );
}

#[test]
fn the_guest_env_is_only_path_home_term_and_the_proxy() {
    let env = guest_env();
    let names: Vec<_> = env.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "ALL_PROXY",
            "HOME",
            "HTTPS_PROXY",
            "HTTP_PROXY",
            "PATH",
            "TERM",
            "all_proxy",
            "http_proxy",
            "https_proxy"
        ]
    );
    assert_eq!(env["HOME"], "/work");
    assert_eq!(env["HTTPS_PROXY"], "http://127.0.0.1:3128");
    assert_eq!(env["all_proxy"], "socks5h://127.0.0.1:3128");
}

#[test]
fn never_runs_wsl_shutdown_or_writes_wslconfig() {
    // What the module can build: the document, the kernel command line, the
    // guest env and every path it writes. And it starts no process at all.
    let home = Path::new(r"C:\h");
    let mut built = vec![
        system_doc(&spec(), &boot()).to_string(),
        KERNEL_CMDLINE.to_string(),
    ];
    built.extend(guest_env().into_iter().map(|(k, v)| format!("{k}={v}")));
    built.extend(created_paths(home).iter().map(|p| p.display().to_string()));
    let sources = [
        include_str!("../vm_doc.rs"),
        include_str!("../vm_disk.rs"),
        include_str!("../vm_vhd.rs"),
        include_str!("../vm_api.rs"),
        include_str!("../vm_bridge.rs"),
        include_str!("../vm_grants.rs"),
        include_str!("../vm_hcs.rs"),
        include_str!("../vm_remove.rs"),
        include_str!("../vm_session.rs"),
        include_str!("../vm_socket.rs"),
    ];
    built.extend(sources.iter().map(|s| s.to_string()));
    for text in &built {
        let low = text.to_lowercase();
        for bad in [
            "wsl.exe",
            "--shutdown",
            ".wslconfig",
            "command::new",
            "createprocess",
        ] {
            assert!(
                !low.contains(bad),
                "{bad} in {}",
                &text[..text.len().min(80)]
            );
        }
    }
}

#[test]
fn state_lives_under_the_homes_sandbox_vm_folder() {
    let home = Path::new(r"C:\h");
    let vm = home.join("sandbox").join("vm");
    assert_eq!(vm_dir(home), vm);
    let (kernel, initrd) = image(home);
    assert_eq!(kernel, vm.join("image").join("kernel"));
    assert_eq!(initrd, vm.join("image").join("initrd.img"));
    for p in created_paths(home) {
        assert!(p.starts_with(vm_dir(home)), "{}", p.display());
    }
}
