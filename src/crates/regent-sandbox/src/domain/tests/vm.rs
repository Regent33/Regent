use super::*;

struct Fake;

#[async_trait]
impl VmSession for Fake {
    async fn run(&self, cmd: &str, _: &str, _: Duration) -> Result<CommandOutput, SandboxError> {
        Ok(CommandOutput {
            code: Some(0),
            stdout: cmd.as_bytes().to_vec(),
            ..Default::default()
        })
    }
    async fn stop(&self) {}
}

#[async_trait]
impl VmHost for Fake {
    fn status(&self) -> VmStatus {
        VmStatus::Unavailable("no /dev/kvm".into())
    }
    async fn start(&self, _: &VmSpec) -> Result<Box<dyn VmSession>, SandboxError> {
        Ok(Box::new(Fake))
    }
    async fn remove(&self) -> Result<RemoveReport, SandboxError> {
        Ok(RemoveReport::default())
    }
}

#[tokio::test]
async fn the_traits_work_as_trait_objects() {
    let host: Box<dyn VmHost> = Box::new(Fake);
    assert_eq!(host.status(), VmStatus::Unavailable("no /dev/kvm".into()));
    let spec = VmSpec {
        workspace: "w".into(),
        memory_mb: 512,
        cpus: 2,
        workspace_read_only: false,
    };
    let session = host.start(&spec).await.unwrap();
    let out = session.run("echo", "/work", Duration::from_secs(1)).await;
    assert_eq!(out.unwrap().stdout, b"echo");
    session.stop().await;
}

#[test]
fn frames_serialize_with_a_tag_and_round_trip() {
    let frames = [
        Frame::Run {
            id: 1,
            cmd: "ls".into(),
            cwd: "/work".into(),
            env: BTreeMap::from([("TERM".into(), "dumb".into())]),
            timeout_ms: 5000,
        },
        Frame::Output {
            id: 1,
            stream: Stream::Stderr,
            bytes: vec![0, 255],
        },
        Frame::Exit { id: 1, code: -1 },
        Frame::Kill { id: 1 },
        Frame::ProxyOpen { conn: 7 },
        Frame::ProxyData {
            conn: 7,
            bytes: b"hi".to_vec(),
        },
    ];
    for f in frames {
        let json = serde_json::to_string(&f).unwrap();
        assert!(json.contains("\"t\":"), "{json}");
        assert_eq!(serde_json::from_str::<Frame>(&json).unwrap(), f);
    }
}

#[test]
fn frames_round_trip_through_the_wire_codec_then_end_cleanly() {
    let frames = [
        Frame::Exit { id: 3, code: 0 },
        Frame::ProxyData {
            conn: 1,
            bytes: vec![],
        },
    ];
    let wire: Vec<u8> = frames.iter().flat_map(encode).collect();
    // A 4-byte little-endian length, then the JSON.
    let first = serde_json::to_vec(&frames[0]).unwrap();
    assert_eq!(wire[..4], (first.len() as u32).to_le_bytes());
    let mut r = &wire[..];
    for f in &frames {
        assert_eq!(read_frame(&mut r).unwrap().as_ref(), Some(f));
    }
    assert!(
        read_frame(&mut r).unwrap().is_none(),
        "closed between frames"
    );
}

#[test]
fn an_oversized_or_torn_frame_is_an_error() {
    let huge = (MAX_FRAME + 1).to_le_bytes();
    let err = read_frame(&mut &huge[..]).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    let mut torn = 10u32.to_le_bytes().to_vec();
    torn.extend(b"{\"t\"");
    assert!(read_frame(&mut &torn[..]).is_err());
    let mut junk = 2u32.to_le_bytes().to_vec();
    junk.extend(b"{}");
    let err = read_frame(&mut &junk[..]).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
}
