use crate::core::config::LockFile;
use crate::error::{Error, Result};
use crate::storage::XdgPaths;
use std::path::Path;

#[derive(Debug, clap::Args)]
pub struct CheckCommand;

impl CheckCommand {
    pub fn run(&self) -> Result<()> {
        let mai_lock = Path::new("mai.lock");
        if !mai_lock.exists() {
            return Err(Error::project_error(
                "mai.lock not found. Run 'mai sync' first.",
            ));
        }

        let lock_file = LockFile::load(mai_lock)?;
        let paths = XdgPaths::new();
        let report = lock_file.verify_integrity(paths.data_dir());

        println!("Lock file integrity check:");
        println!("  {}", report.summary());

        if !report.is_valid() {
            if !report.missing.is_empty() {
                println!("\nMissing packs:");
                for dep in &report.missing {
                    println!(
                        "  - {}/{}@{}",
                        dep.tool.as_deref().unwrap_or("*"),
                        dep.name,
                        dep.version
                    );
                }
            }

            if !report.hash_mismatch.is_empty() {
                println!("\nHash mismatches (content modified):");
                for dep in &report.hash_mismatch {
                    println!(
                        "  - {}/{}@{}",
                        dep.tool.as_deref().unwrap_or("*"),
                        dep.name,
                        dep.version
                    );
                }
            }

            if !report.unreadable.is_empty() {
                println!("\nUnreadable packs:");
                for dep in &report.unreadable {
                    println!(
                        "  - {}/{}@{}",
                        dep.tool.as_deref().unwrap_or("*"),
                        dep.name,
                        dep.version
                    );
                }
            }

            return Err(Error::project_error("Lock file integrity check failed"));
        }

        println!(
            "\n✓ All {} packs verified successfully",
            report.verified.len()
        );
        Ok(())
    }
}
