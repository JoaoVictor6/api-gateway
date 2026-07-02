use std::fmt::format;

use serde::{Deserialize, Serialize};

type ApiManagerServices = Vec<ApiManagerService>;
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct ApiManagerService {
    name: String,
    endpoint: String,
    prefix: String,
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct ApiManagerConfigurationError {
    pub message: String,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct ApiManagerConfiguration {
    services: ApiManagerServices,
}
impl ApiManagerConfiguration {
    #[allow(dead_code)]
    pub fn load(file: &[u8]) -> Result<Self, ApiManagerConfigurationError> {
        let full_config: Self =
            serde_yaml::from_reader(file).map_err(|err| ApiManagerConfigurationError {
                message: format!("Invalid configuration: {}", err),
            })?;
        Ok(full_config)
    }
}

mod tests {
    use super::*;

    #[test]
    fn get_services_configuration() {
        let file = br#"
            services:
                - name: service1
                  endpoint: http://localhost:8080
                  prefix: /service1
        "#;
        let config = ApiManagerConfiguration::load(file).unwrap();

        assert_eq!(config.services.len(), 1);
        assert_eq!(config.services[0].name, "service1");
        assert_eq!(config.services[0].endpoint, "http://localhost:8080");
        assert_eq!(config.services[0].prefix, "/service1");
    }
    #[test]
    fn throws_domain_error() {
        let file = br#"
            servicesdasaddasservice1
        "#;
        match ApiManagerConfiguration::load(file) {
            Ok(_) => panic!("Invalid way"),
            Err(err) => assert!(err.message.contains("Invalid configuration: ")),
        }
    }
}
