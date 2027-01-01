use plugin_toolkit::service::{Runtime, ServiceBackend};

#[derive(Debug, Clone, Copy)]
pub struct TraefikBackend;

impl ServiceBackend for TraefikBackend {
    fn provider(&self) -> &str {
        "traefik"
    }

    fn runtimes(&self) -> Vec<Runtime> {
        vec![Runtime::Docker, Runtime::Podman, Runtime::Lxc, Runtime::Vm]
    }

    fn default_port(&self) -> u16 {
        8080
    }

    fn data_paths(&self) -> Vec<String> {
        vec!["/config".to_owned()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_provider() {
        assert_eq!(TraefikBackend.provider(), "traefik");
    }
}
