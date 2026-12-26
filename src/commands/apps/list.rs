use std::process::ExitCode;

use anyhow::Result;

use crate::apps::list::list_apps;
use crate::args::apps::list::ListArgs;
use crate::commands::Command;
use crate::context::Context;

impl Command for ListArgs {
    fn run(self, ctx: &mut Context) -> Result<ExitCode> {
        let result = list_apps(&ctx.config, self.query.as_deref())?;

        if let Some(warning) = result.warning {
            ctx.output.warn(warning);
        }

        if result.installed_count == 0 {
            ctx.output.warn("There aren't any apps installed.");
            return Ok(ExitCode::from(1));
        }

        let header = match self.query.as_deref().filter(|query| !query.is_empty()) {
            Some(query) => format!("Installed apps matching '{query}':"),
            None => "Installed apps:".to_owned(),
        };
        ctx.output.print(header);

        if !result.rows.is_empty() {
            ctx.output.print("Name\tVersion\tSource\tUpdated\tInfo");
            for row in result.rows {
                ctx.output.print(format!(
                    "{}\t{}\t{}\t{}\t{}",
                    row.name,
                    row.version.as_deref().unwrap_or_default(),
                    row.source.as_deref().unwrap_or_default(),
                    row.updated.as_deref().unwrap_or("-"),
                    row.info
                ));
            }
        }

        Ok(ExitCode::SUCCESS)
    }
}
