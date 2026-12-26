use std::process::{Command as ProcessCommand, ExitCode, Stdio};

use anyhow::{Context as _, Result, bail};
use serde::Serialize;
use serde_json::ser::PrettyFormatter;

use crate::args::apps::cat::CatArgs;
use crate::commands::Command;
use crate::context::Context;
use crate::manifests::lookup::resolve_manifest;

impl Command for CatArgs {
    fn run(self, ctx: &mut Context) -> Result<ExitCode> {
        let lookup = resolve_manifest(&ctx.config, &self.app)?;
        let Some(manifest) = lookup.manifest else {
            let source = if let Some(bucket) = lookup.bucket {
                format!(" from '{bucket}' bucket")
            } else if let Some(url) = lookup.url {
                format!(" at '{url}'")
            } else {
                String::new()
            };
            bail!("Couldn't find manifest for '{}'{source}.", lookup.app);
        };

        let pretty = pretty_json(&manifest)?;

        if let Some(style) = ctx
            .config
            .cat_style
            .as_deref()
            .filter(|style| !style.is_empty())
            && run_bat(style, &pretty)?
        {
            return Ok(ExitCode::SUCCESS);
        }

        ctx.output.print(pretty);
        Ok(ExitCode::SUCCESS)
    }
}

fn pretty_json(value: &serde_json::Value) -> Result<String> {
    let mut buffer = Vec::new();
    let formatter = PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut buffer, formatter);
    value
        .serialize(&mut serializer)
        .context("failed to format manifest as JSON")?;
    String::from_utf8(buffer).context("manifest JSON is not valid UTF-8")
}

fn run_bat(style: &str, content: &str) -> Result<bool> {
    use std::io::Write;

    let mut child = match ProcessCommand::new("bat")
        .args(["--no-paging", "--style", style, "--language", "json"])
        .stdin(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(err) => return Err(err).context("failed to start bat"),
    };

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(content.as_bytes())
            .context("failed to write manifest to bat")?;
    }

    let status = child.wait().context("failed to wait for bat")?;
    if !status.success() {
        bail!("bat exited with {status}");
    }

    Ok(true)
}
