use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;
use zed::settings::ContextServerSettings;
use zed_extension_api::{
    self as zed, serde_json, Command, ContextServerConfiguration, ContextServerId, Project, Result,
};

const CONTEXT_SERVER_ID: &str = "mcp-server-unity";
const DEFAULT_SERVER_SOURCE: &str = "mcpforunityserver";
const UVX_COMMAND: &str = "uvx";

#[derive(Debug, Default, Deserialize, JsonSchema)]
struct UnityContextServerSettings {
    /// Path to the `uvx` executable. Leave unset to use `uvx` from `PATH`.
    #[serde(default)]
    uvx_path: Option<String>,
    /// Unity instance to target by default: project name, hash, or `Name@hash`.
    #[serde(default)]
    default_instance: Option<String>,
    /// Source passed to `uvx --from`. Defaults to `mcpforunityserver`.
    /// May be a pinned package spec, git URL, or local server directory.
    #[serde(default)]
    server_source: Option<String>,
    /// Extra environment variables for the Unity MCP server process.
    #[serde(default)]
    env: BTreeMap<String, String>,
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

impl UnityContextServerSettings {
    fn uvx_executable(&self) -> String {
        non_empty(self.uvx_path.clone()).unwrap_or_else(|| UVX_COMMAND.to_owned())
    }

    fn server_source(&self) -> String {
        non_empty(self.server_source.clone()).unwrap_or_else(|| DEFAULT_SERVER_SOURCE.to_owned())
    }

    fn args(&self) -> Vec<String> {
        let mut args = vec![
            "--from".to_owned(),
            self.server_source(),
            "mcp-for-unity".to_owned(),
            "--transport".to_owned(),
            "stdio".to_owned(),
        ];

        if let Some(instance) = non_empty(self.default_instance.clone()) {
            args.push("--default-instance".to_owned());
            args.push(instance);
        }

        args
    }
}

struct UnityModelContextExtension;

impl zed::Extension for UnityModelContextExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let settings = ContextServerSettings::for_project(CONTEXT_SERVER_ID, project)?;
        let settings: UnityContextServerSettings = match settings.settings {
            Some(value) => serde_json::from_value(value)
                .map_err(|err| format!("invalid `{CONTEXT_SERVER_ID}` settings: {err}"))?,
            None => UnityContextServerSettings::default(),
        };

        let uvx = settings.uvx_executable();
        let probe = zed::process::Command::new(&uvx)
            .arg("--version")
            .output()
            .map_err(|err| {
                format!(
                    "failed to run `{uvx} --version`: {err}. Install uv (https://docs.astral.sh/uv/) \
                     or set `context_servers.{CONTEXT_SERVER_ID}.settings.uvx_path` to the full path of uvx."
                )
            })?;
        if probe.status != Some(0) {
            let stderr = String::from_utf8_lossy(&probe.stderr);
            let detail = stderr.trim();
            return Err(if detail.is_empty() {
                format!("`{uvx} --version` exited with status {:?}", probe.status)
            } else {
                format!("`{uvx} --version` failed: {detail}")
            });
        }

        Ok(Command {
            command: uvx,
            args: settings.args(),
            env: settings.env.into_iter().collect(),
        })
    }

    fn context_server_configuration(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        let installation_instructions =
            include_str!("../configuration/installation_instructions.md").to_owned();
        let default_settings = include_str!("../configuration/default_settings.jsonc").to_owned();
        let settings_schema =
            serde_json::to_string(&schemars::schema_for!(UnityContextServerSettings))
                .map_err(|err| err.to_string())?;

        Ok(Some(ContextServerConfiguration {
            installation_instructions,
            settings_schema,
            default_settings,
        }))
    }
}

zed::register_extension!(UnityModelContextExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_args_run_pypi_server_over_stdio() {
        let settings = UnityContextServerSettings::default();

        assert_eq!(
            settings.args(),
            vec![
                "--from",
                "mcpforunityserver",
                "mcp-for-unity",
                "--transport",
                "stdio",
            ]
        );
    }

    #[test]
    fn blank_values_fall_back_to_defaults() {
        let settings = UnityContextServerSettings {
            uvx_path: Some("  ".to_owned()),
            default_instance: Some("".to_owned()),
            server_source: Some("\t".to_owned()),
            env: BTreeMap::new(),
        };

        assert_eq!(settings.uvx_executable(), "uvx");
        assert_eq!(settings.server_source(), "mcpforunityserver");
        assert!(!settings.args().contains(&"--default-instance".to_owned()));
    }

    #[test]
    fn settings_schema_lists_optional_fields() {
        let schema =
            serde_json::to_value(schemars::schema_for!(UnityContextServerSettings)).unwrap();
        let properties = schema["properties"].as_object().expect("properties");
        for name in ["uvx_path", "default_instance", "server_source", "env"] {
            assert!(properties.contains_key(name), "missing {name} in {schema}");
        }
        let required = schema.get("required").and_then(|value| value.as_array());
        assert!(
            required.is_none_or(|required| required.is_empty()),
            "unexpected required fields: {schema}"
        );
    }

    #[test]
    fn configured_source_and_instance_are_passed_to_server() {
        let settings = UnityContextServerSettings {
            uvx_path: None,
            default_instance: Some("MyProject".to_owned()),
            server_source: Some("mcpforunityserver==10.3.0".to_owned()),
            env: BTreeMap::new(),
        };

        assert_eq!(
            settings.args(),
            vec![
                "--from",
                "mcpforunityserver==10.3.0",
                "mcp-for-unity",
                "--transport",
                "stdio",
                "--default-instance",
                "MyProject",
            ]
        );
    }
}
