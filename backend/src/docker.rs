use std::collections::HashMap;

use anyhow::{Context, Result};
use bollard::container::{ListContainersOptions, LogOutput, LogsOptions};
use bollard::Docker;
use futures_util::Stream;

use crate::models::ContainerInfo;

#[derive(Clone)]
pub struct DockerClient {
    docker: Docker,
}

impl DockerClient {
    pub fn new(socket_path: &str) -> Result<Self> {
        let docker = Docker::connect_with_unix(socket_path, 120, bollard::API_DEFAULT_VERSION)
            .context("Failed to connect to Docker socket")?;
        tracing::info!(socket = socket_path, "Connected to Docker daemon");
        Ok(Self { docker })
    }

    pub async fn list_containers(
        &self,
        label_filter: Option<&str>,
    ) -> Result<Vec<ContainerInfo>> {
        let mut filters = HashMap::new();
        filters.insert("status", vec!["running"]);

        if let Some(label) = label_filter {
            filters.insert("label", vec![label]);
        }

        let options = ListContainersOptions {
            all: false,
            filters,
            ..Default::default()
        };

        let containers = self
            .docker
            .list_containers(Some(options))
            .await
            .context("Failed to list Docker containers")?;

        let result = containers
            .into_iter()
            .map(|c| {
                let id = c.id.unwrap_or_default();
                let name = c
                    .names
                    .and_then(|names| names.into_iter().next())
                    .unwrap_or_default()
                    .trim_start_matches('/')
                    .to_string();
                let image = c.image.unwrap_or_default();
                let status = c.status.unwrap_or_default();

                ContainerInfo {
                    id,
                    name,
                    image,
                    status,
                }
            })
            .collect();

        Ok(result)
    }

    pub fn stream_logs(
        &self,
        container_id: &str,
        since: i64,
    ) -> impl Stream<Item = Result<LogOutput, bollard::errors::Error>> + '_ {
        let options = LogsOptions::<String> {
            follow: true,
            stdout: true,
            stderr: true,
            since,
            timestamps: true,
            tail: "all".to_string(),
            ..Default::default()
        };

        self.docker.logs(container_id, Some(options))
    }

    pub fn inner(&self) -> &Docker {
        &self.docker
    }
}
