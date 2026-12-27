use super::*;

#[test]
fn inbound_hooks_require_verifiers_but_outbound_delivery_does_not() {
    if let Ok(flag) = std::env::var("REGENT_REGISTRY_FIXTURE") {
        let mut delivery = Registry::new();
        register_asia_and_work_platforms(&mut delivery, false);
        let mut ingress = Registry::new();
        register_asia_and_work_platforms(&mut ingress, true);
        for platform in ["jira", "azure_devops"] {
            assert!(delivery.contains_key(platform));
            assert_eq!(
                ingress.contains_key(platform),
                flag == "complete",
                "{platform}"
            );
        }
        return;
    }
    for mode in ["missing", "partial", "complete"] {
        let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
        cmd.env_clear()
            .env("REGENT_REGISTRY_FIXTURE", mode)
            .arg("inbound_hooks_require_verifiers_but_outbound_delivery_does_not");
        for key in [
            "JIRA_EMAIL",
            "JIRA_API_TOKEN",
            "JIRA_BASE_URL",
            "AZURE_DEVOPS_PAT",
            "AZURE_DEVOPS_ORG_URL",
        ] {
            cmd.env(key, "fixture");
        }
        if mode != "missing" {
            cmd.env("AZURE_DEVOPS_BASIC_USER", "fixture");
        }
        if mode == "complete" {
            cmd.env("AZURE_DEVOPS_BASIC_PASS", "fixture")
                .env("JIRA_WEBHOOK_SECRET", "fixture");
        }
        assert!(cmd.status().unwrap().success());
    }
}
