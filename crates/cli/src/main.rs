//! TTstack CLI — manage your private cloud from the command line.

mod client;
mod deploy;
mod image_builder;

use clap::{Parser, Subcommand};
use client::Client;
use ruc::*;
use ttcore::api::*;
use ttcore::model::*;

/// TTstack — lightweight private cloud for developers and small teams.
#[derive(Parser)]
#[command(name = "tt", version, about)]
struct Cli {
    /// Controller address; saved credentials are reused only for the same address.
    #[arg(long, short, global = true)]
    server: Option<String>,

    /// API key for controller authentication.
    #[arg(long, short = 'k', global = true, env = "TT_API_KEY")]
    api_key: Option<String>,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Configure the controller address and optional API key.
    Config {
        /// Controller address, e.g. "10.0.0.1:9200".
        addr: String,
        /// API key for authentication (optional).
        #[arg(long, short = 'k', env = "TT_API_KEY")]
        api_key: Option<String>,
    },
    /// Show technical engine/storage support, including experimental platforms.
    Capabilities {
        /// Print the complete versioned matrix as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Show fleet-wide status.
    Status,
    /// Manage physical hosts.
    Host {
        #[command(subcommand)]
        action: HostCmd,
    },
    /// Manage environments.
    Env {
        #[command(subcommand)]
        action: EnvCmd,
    },
    /// Manage images.
    Image {
        #[command(subcommand)]
        action: ImageCmd,
    },
    /// Deploy TTstack to local or remote hosts.
    Deploy {
        #[command(subcommand)]
        action: DeployCmd,
    },
}

#[derive(Subcommand)]
enum HostCmd {
    /// Register a new host by its agent address.
    Add {
        /// Agent address, e.g. "10.0.0.2:9100".
        addr: String,
    },
    /// List all hosts.
    List,
    /// Show host details.
    Show { id: String },
    /// Remove a host from the fleet.
    Remove { id: String },
    /// Forget an offline host and print orphaned VMs; does not stop or delete them.
    Detach { id: String },
}

#[derive(Subcommand)]
enum EnvCmd {
    /// Inspect or explicitly manage one lightweight disk recovery point.
    Backup {
        #[command(subcommand)]
        action: BackupCmd,
    },
    /// Create a new environment with VMs.
    Create {
        /// Environment name.
        name: String,
        /// Image name (repeatable).
        #[arg(long, short, required = true)]
        image: Vec<String>,
        /// Engine type: qemu, firecracker, docker (Linux); bhyve, jail (experimental FreeBSD).
        #[arg(long, default_value = "qemu")]
        engine: String,
        /// CPU cores per VM.
        #[arg(long)]
        cpu: Option<u32>,
        /// Memory per VM in MiB.
        #[arg(long)]
        mem: Option<u32>,
        /// Disk size in MiB: QEMU defaults to 40960; Firecracker defaults to image size.
        #[arg(long)]
        disk: Option<u32>,
        /// Duplicate each image N times.
        #[arg(long, default_value_t = 1)]
        dup: u32,
        /// TCP guest port to expose (repeatable); host ports are allocated automatically.
        #[arg(long, short)]
        port: Vec<u16>,
        /// Environment lifetime in seconds (default 21600; 0 = no expiry).
        #[arg(long)]
        lifetime: Option<u64>,
        /// Block routed outgoing traffic (unsupported for Docker; not host/VM isolation).
        #[arg(long)]
        deny_outgoing: bool,
        /// Isolate from other guests, host services and private networks (Linux QEMU/Firecracker).
        #[arg(long)]
        isolated_network: bool,
        /// JSON file mapping file names to UTF-8 contents for a read-only Firecracker config drive.
        #[arg(long)]
        guest_config: Option<std::path::PathBuf>,
        /// Owner label, not an access control (defaults to $USER).
        #[arg(long)]
        owner: Option<String>,
        /// Initial SSH keys for QEMU/prepared Firecracker; root keys for experimental Jail.
        #[arg(long)]
        ssh_key: Vec<String>,
        /// Initial SSH account (defaults to root; requires --ssh-key).
        #[arg(long)]
        ssh_user: Option<Box<str>>,
        /// Grant unrestricted passwordless guest sudo to the initial SSH account.
        #[arg(long)]
        ssh_sudo: bool,
    },
    /// List all environments.
    List,
    /// Show environment details.
    Show { name: String },
    /// Delete an environment.
    Delete { name: String },
    /// Stop all VMs in an environment.
    Stop { name: String },
    /// Start all VMs in an environment.
    Start { name: String },
    /// Change one stopped QEMU/Firecracker VM; disk can only grow. Inspect env show for VM IDs.
    Resize {
        vm_id: String,
        #[arg(long)]
        cpu: u32,
        #[arg(long)]
        mem: u32,
        /// Root disk MiB, excluding the configuration drive.
        #[arg(long)]
        disk: u32,
    },
}

#[derive(Subcommand)]
enum BackupCmd {
    /// Show support, revision, recovery point, pending work and retirement status.
    Show { vm_id: String },
    /// Create/refresh a stopped VM's backup; the agent must explicitly enable admission.
    Create(BackupArgs),
    /// Overwrite the stopped VM's disk with this recovery point; retains the backup.
    Restore {
        #[command(flatten)]
        args: BackupArgs,
        #[arg(long)]
        generation: String,
    },
    /// Remove the recovery point and its retired generations from a stopped VM.
    Delete(BackupArgs),
}

#[derive(clap::Args)]
struct BackupArgs {
    vm_id: String,
    /// Reuse the printed UUID for an exact retry after a lost response.
    #[arg(long, requires = "expected_revision")]
    operation_id: Option<String>,
    /// Reuse the printed revision with --operation-id, never substitute a new one on retry.
    #[arg(long, requires = "operation_id")]
    expected_revision: Option<String>,
}

#[derive(Subcommand)]
enum ImageCmd {
    /// List file/zvol images reported by online hosts (excludes Docker images).
    List,
    /// List built-in image recipes that can be auto-created.
    Recipes,
    /// Create an image locally from a built-in recipe; run on the intended agent host.
    Create {
        /// Recipe name (see 'tt image recipes'), or "all".
        name: String,
        /// Image directory (for non-Docker engines).
        #[arg(long, default_value = "/home/ttstack/images")]
        image_dir: String,
        /// Filter only bulk creation with name "all" (docker, firecracker, qemu, jail).
        #[arg(long)]
        engine: Option<String>,
    },
}

#[derive(Subcommand)]
enum DeployCmd {
    /// Deploy agent on this Linux/systemd host (requires root).
    Agent {
        /// Path to release binaries directory.
        #[arg(long, default_value = "./target/release")]
        release_dir: String,
    },
    /// Deploy controller on this Linux/systemd host (requires root).
    Ctl {
        /// Path to release binaries directory.
        #[arg(long, default_value = "./target/release")]
        release_dir: String,
    },
    /// Deploy agent and controller on this Linux/systemd host (requires root).
    All {
        /// Path to release binaries directory.
        #[arg(long, default_value = "./target/release")]
        release_dir: String,
    },
    /// Distributed deploy to all hosts defined in a config file.
    Dist {
        /// Path to deploy config (TOML format).
        #[arg(default_value = "deploy.toml")]
        config: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    if let Cmd::Config { addr, api_key } = &cli.cmd {
        if let Err(e) = client::save_config(addr, api_key.as_deref()) {
            eprintln!("Failed to save config: {e}");
            std::process::exit(1);
        }
        println!("Controller set to: {addr}");
        if api_key.is_some() {
            println!("API key saved.");
        }
        return;
    }

    // Deploy and image-create commands don't need a controller
    if let Cmd::Deploy { action } = &cli.cmd {
        let result = match action {
            DeployCmd::Agent { release_dir } => deploy::deploy_local("agent", release_dir).await,
            DeployCmd::Ctl { release_dir } => deploy::deploy_local("ctl", release_dir).await,
            DeployCmd::All { release_dir } => deploy::deploy_local("all", release_dir).await,
            DeployCmd::Dist { config } => deploy::deploy_distributed(config).await,
        };
        if let Err(e) = result {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return;
    }

    if let Cmd::Image {
        action: ImageCmd::Recipes,
    } = &cli.cmd
    {
        image_builder::list_recipes();
        return;
    }

    if let Cmd::Image {
        action:
            ImageCmd::Create {
                name,
                image_dir,
                engine,
            },
    } = &cli.cmd
    {
        let dir = std::path::Path::new(image_dir);
        let result = if name == "all" {
            if let Some(eng) = engine {
                image_builder::create_all_for_engine(eng, dir).await
            } else {
                image_builder::create_all(dir).await
            }
        } else {
            image_builder::create_image(name, dir).await
        };
        if let Err(e) = result {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return;
    }

    let saved = client::load_config();
    let (addr, api_key) = if let Some(server) = cli.server {
        let key = saved.filter(|c| c.addr == server).and_then(|c| c.api_key);
        (server, cli.api_key.or(key))
    } else if let Some(cfg) = saved {
        (cfg.addr, cli.api_key.or(cfg.api_key))
    } else {
        eprintln!("No controller address. Run: tt config <addr>");
        std::process::exit(1);
    };

    let c = Client::new(&addr, api_key.as_deref()).unwrap_or_else(|e| {
        eprintln!("Cannot initialize client: {e}");
        std::process::exit(1);
    });

    let result = match cli.cmd {
        Cmd::Config { .. } | Cmd::Deploy { .. } => unreachable!(),
        Cmd::Status => cmd_status(&c).await,
        Cmd::Capabilities { json } => cmd_capabilities(&c, json).await,
        Cmd::Host { action } => cmd_host(&c, action).await,
        Cmd::Env { action } => cmd_env(&c, action).await,
        Cmd::Image { action } => cmd_image(&c, action).await,
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

// ── Command Implementations ─────────────────────────────────────────

async fn cmd_capabilities(c: &Client, json: bool) -> Result<()> {
    let matrix: ttcore::capability::Matrix = c.get("/api/capabilities").await?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&matrix).c(d!("capability matrix"))?
        );
        return Ok(());
    }
    println!(
        "{:<13} {:<7} {:<23} CAPABILITIES",
        "ENGINE", "STORAGE", "PLATFORM"
    );
    for entry in matrix.combinations {
        let platform = format!(
            "{}{}",
            entry.platform,
            if entry.experimental {
                " (experimental)"
            } else {
                ""
            }
        );
        let enabled = entry
            .features
            .iter()
            .filter(|f| f.supported)
            .map(|f| f.tag.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "{:<13} {:<7} {:<23} {}",
            entry.engine,
            entry.storage,
            platform,
            if enabled.is_empty() {
                "unsupported"
            } else {
                &enabled
            }
        );
    }
    println!(
        "Host prerequisites and VM eligibility are checked separately. Use 'tt host show ID' for the current host report."
    );
    Ok(())
}

async fn cmd_status(c: &Client) -> Result<()> {
    let s: FleetStatus = c.get("/api/status").await?;
    println!("Fleet Status");
    println!("  Hosts:   {}/{} online", s.hosts_online, s.hosts);
    println!("  VMs:     {}", s.total_vms);
    println!("  Envs:    {}", s.total_envs);
    println!("  CPU:     {}/{} cores", s.cpu_used, s.cpu_total);
    println!("  Memory:  {}/{} MB", s.mem_used, s.mem_total);
    println!("  Disk:    {}/{} MB", s.disk_used, s.disk_total);
    Ok(())
}

async fn cmd_host(c: &Client, action: HostCmd) -> Result<()> {
    match action {
        HostCmd::Add { addr } => {
            let host: Host = c.post("/api/hosts", &RegisterHostReq { addr }).await?;
            println!("Host registered: {} ({})", host.id, host.addr);
            println!("  Engines: {:?}", host.engines);
            println!("  Storage: {}", host.storage);
            println!(
                "  Resources: {} CPU, {} MB RAM, {} MB disk",
                host.resource.cpu_total, host.resource.mem_total, host.resource.disk_total
            );
        }
        HostCmd::List => {
            let hosts: Vec<Host> = c.get("/api/hosts").await?;
            if hosts.is_empty() {
                println!("No hosts registered.");
                return Ok(());
            }
            println!(
                "{:<12} {:<22} {:<8} {:>6} {:>8} {:>8}",
                "ID", "ADDR", "STATE", "CPU", "MEM(MB)", "VMs"
            );
            for h in hosts {
                println!(
                    "{:<12} {:<22} {:<8} {:>3}/{:<3} {:>4}/{:<4} {:>4}",
                    h.id,
                    h.addr,
                    format!("{:?}", h.state).to_lowercase(),
                    h.resource.cpu_used,
                    h.resource.cpu_total,
                    h.resource.mem_used,
                    h.resource.mem_total,
                    h.resource.vm_count,
                );
            }
        }
        HostCmd::Show { id } => {
            let h: Host = c.get(&format!("/api/hosts/{id}")).await?;
            println!("Host: {}", h.id);
            println!("  Address:  {}", h.addr);
            println!("  State:    {:?}", h.state);
            println!("  Engines:  {:?}", h.engines);
            println!("  Storage:  {}", h.storage);
            println!(
                "  CPU:      {}/{}",
                h.resource.cpu_used, h.resource.cpu_total
            );
            println!(
                "  Memory:   {}/{} MB",
                h.resource.mem_used, h.resource.mem_total
            );
            println!(
                "  Disk:     {}/{} MB",
                h.resource.disk_used, h.resource.disk_total
            );
            println!("  VMs:      {}", h.resource.vm_count);
            if let Some(report) = &h.capability_report {
                println!(
                    "  Capability report: v{}{}",
                    report.version,
                    if h.state == HostState::Offline {
                        " (last known; host offline)"
                    } else {
                        ""
                    }
                );
                println!(
                    "  Backup admission: {}",
                    if report.backup_admission {
                        "enabled"
                    } else {
                        "disabled"
                    }
                );
                for entry in &report.engines {
                    if !h.engines.contains(&entry.engine) {
                        continue;
                    }
                    let enabled = entry
                        .features
                        .iter()
                        .filter(|f| f.enabled)
                        .map(|f| f.tag.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    println!("    {}: {}", entry.engine, enabled);
                    for feature in entry.features.iter().filter(|f| !f.enabled) {
                        println!(
                            "      {}: {}",
                            feature.tag,
                            feature.reason.as_deref().unwrap_or("not enabled")
                        );
                    }
                }
            } else {
                println!("  Legacy capabilities: {}", h.capabilities.join(", "));
            }
        }
        HostCmd::Detach { id } => {
            let orphans: Vec<Vm> = c.post(&format!("/api/hosts/{id}/detach"), &()).await?;
            println!(
                "{}",
                serde_json::to_string_pretty(&orphans).c(d!("orphan report"))?
            );
            eprintln!(
                "Host {id} detached. Listed guests may still be running; reclaim them on that host separately."
            );
        }
        HostCmd::Remove { id } => {
            c.delete(&format!("/api/hosts/{id}")).await?;
            println!("Host removed: {id}");
        }
    }
    Ok(())
}

async fn cmd_env(c: &Client, action: EnvCmd) -> Result<()> {
    match action {
        EnvCmd::Backup { action } => cmd_backup(c, action).await?,
        EnvCmd::Create {
            name,
            image,
            engine,
            cpu,
            mem,
            disk,
            dup,
            port,
            lifetime,
            deny_outgoing,
            isolated_network,
            guest_config,
            owner,
            ssh_key,
            ssh_user,
            ssh_sudo,
        } => {
            let engine: Engine = engine.parse().map_err(|e: String| eg!(e))?;
            let guest_config: ttcore::guest_config::GuestConfig = match guest_config {
                Some(path) => {
                    use std::io::Read;
                    let mut bytes = Vec::new();
                    std::fs::File::open(path)
                        .c(d!("open guest config"))?
                        .take(512 * 1024 + 1)
                        .read_to_end(&mut bytes)
                        .c(d!("read guest config"))?;
                    if bytes.len() > 512 * 1024 {
                        return Err(eg!("guest config JSON exceeds 512 KiB"));
                    }
                    serde_json::from_slice(&bytes).map_err(|_| eg!("guest config must be a JSON object of file names and UTF-8 strings (maximum input 512 KiB)"))?
                }
                None => Default::default(),
            };
            ttcore::guest_config::validate(engine, &guest_config, isolated_network)
                .map_err(|e| eg!(e))?;

            let owner = owner
                .or_else(|| std::env::var("USER").ok())
                .unwrap_or_else(|| "default".to_string());

            // Resolve SSH keys: if a value looks like a file path, read it
            let ssh_keys: Vec<String> = ssh_key
                .into_iter()
                .map(|k| {
                    if (k.ends_with(".pub") || k.starts_with('/') || k.starts_with("~/"))
                        && !k.starts_with("ssh-")
                    {
                        let path = if k.starts_with("~/") {
                            k.replacen("~", &std::env::var("HOME").unwrap_or_default(), 1)
                        } else {
                            k.clone()
                        };
                        std::fs::read_to_string(&path)
                            .map(|s| s.trim().to_string())
                            .map_err(|e| eg!("cannot read SSH public key {}: {}", path, e))
                    } else {
                        Ok(k)
                    }
                })
                .collect::<Result<Vec<_>>>()?;

            validate_vm_options(engine, disk, deny_outgoing, &ssh_keys, &port)
                .map_err(|e| eg!(e))?;
            let ssh = resolve_cli_ssh(
                engine,
                ssh_user.as_deref(),
                ssh_sudo,
                &ssh_keys,
                &guest_config,
            )
            .map_err(|e| eg!(e))?;

            if dup == 0 || (image.len() as u64) * u64::from(dup) > MAX_VMS as u64 {
                return Err(eg!(
                    "replicas must be positive and total VM count must not exceed {}",
                    MAX_VMS
                ));
            }
            let mut vms = Vec::new();
            for img in &image {
                for _ in 0..dup {
                    vms.push(VmSpec {
                        ssh: ssh.clone(),
                        image: img.clone(),
                        engine,
                        cpu,
                        mem,
                        disk,
                        ports: port.clone(),
                        deny_outgoing,
                        isolated_network,
                        guest_config: guest_config.clone(),
                        ssh_keys: vec![],
                    });
                }
            }

            let req = CreateEnvReq {
                id: name.clone(),
                owner,
                vms,
                lifetime,
                ssh_keys,
            };

            let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(600);
            let mut detail: EnvDetail = c.post("/api/envs", &req).await?;
            eprintln!("Creating environment {name}; you can inspect it with 'tt env show {name}'.");
            eprintln!("Expiry: {}", expiry_label(detail.env.expires_at));
            while detail.env.state == EnvState::Creating {
                if tokio::time::Instant::now() >= deadline {
                    return Err(eg!(
                        "creation is still in progress; inspect it with 'tt env show {}'",
                        name
                    ));
                }
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                detail = c.get(&format!("/api/envs/{name}")).await?;
            }
            if detail.env.state != EnvState::Active {
                return Err(eg!(
                    "environment {} is {:?}; resources retained. {}. Inspect with 'tt env show {}' or clean up with 'tt env delete {}'",
                    name,
                    detail.env.state,
                    detail.warnings.join("; "),
                    name,
                    name
                ));
            }
            println!("Environment created: {name}");
            println!("  VMs: {}", detail.vms.len());
            for vm in &detail.vms {
                println!(
                    "    {} [{}] {} — {}  ports: {:?}",
                    vm.id, vm.engine, vm.image, vm.ip, vm.port_map
                );
            }
            print_access(c, &detail.vms).await;
            for w in &detail.warnings {
                eprintln!("  warning: {w}");
            }
        }
        EnvCmd::List => {
            let envs: Vec<Env> = c.get("/api/envs").await?;
            if envs.is_empty() {
                println!("No environments.");
                return Ok(());
            }
            println!(
                "{:<16} {:<12} {:<8} {:>4}  EXPIRES",
                "NAME", "OWNER", "STATE", "VMs"
            );
            for e in envs {
                println!(
                    "{:<16} {:<12} {:<8} {:>4}  {}",
                    e.id,
                    e.owner,
                    format!("{:?}", e.state).to_lowercase(),
                    e.vm_ids.len(),
                    expiry_label(e.expires_at),
                );
            }
        }
        EnvCmd::Show { name } => {
            let detail: EnvDetail = c.get(&format!("/api/envs/{name}")).await?;
            println!("Environment: {}", detail.env.id);
            println!("  Owner:   {}", detail.env.owner);
            println!("  State:   {:?}", detail.env.state);
            println!("  VMs:     {}", detail.vms.len());
            println!("  Expiry:  {}", expiry_label(detail.env.expires_at));
            for warning in &detail.warnings {
                eprintln!("  warning: {warning}");
            }
            println!();
            if !detail.vms.is_empty() {
                let id_width = detail
                    .vms
                    .iter()
                    .map(|v| v.id.len())
                    .max()
                    .unwrap_or(2)
                    .max(2);
                let image_width = detail
                    .vms
                    .iter()
                    .map(|v| v.image.len())
                    .max()
                    .unwrap_or(5)
                    .max(5);
                println!(
                    "  {:<id_width$} {:<image_width$} {:<10} {:<8} {:<16} PORTS",
                    "ID", "IMAGE", "ENGINE", "STATE", "IP"
                );
                for vm in &detail.vms {
                    let ports: String = vm
                        .port_map
                        .iter()
                        .map(|(g, h)| format!("{h}->{g}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    println!(
                        "  {:<id_width$} {:<image_width$} {:<10} {:<8} {:<16} {}",
                        vm.id,
                        vm.image,
                        vm.engine.to_string(),
                        vm.state.to_string(),
                        vm.ip,
                        ports
                    );
                    if let Some(target) = vm.pending_resources {
                        println!(
                            "    Pending resources: {} vCPU, {} MiB memory, {} MiB root disk; retry this target before starting",
                            target.cpu, target.mem, target.disk
                        );
                    }
                    if let Some(error) = vm
                        .ssh
                        .as_ref()
                        .and_then(|ssh| ssh.observation_error.as_deref())
                    {
                        println!("    SSH observation: {error}");
                    }
                    if vm.backup.has_artifacts() || vm.backup.last_result.is_some() {
                        println!(
                            "    Backup: {} ({} retired, {} MiB reserved)",
                            vm.backup.current.as_ref().map_or("none", |g| g.id.as_str()),
                            vm.backup.retired.len(),
                            vm.backup.reserved_mib()
                        );
                        if let Some(pending) = &vm.backup.pending {
                            println!(
                                "    Backup operation: {} {:?}; {}",
                                pending.request.operation_id,
                                pending.request.action,
                                pending.error.as_deref().unwrap_or("pending")
                            );
                        }
                        if let Some(pending) = &vm.backup.forwarding {
                            println!("    Backup outcome unresolved: {}", pending.operation_id);
                        }
                        if let Some(error) = &vm.backup.cleanup_error {
                            println!("    Backup cleanup: {error}");
                        }
                    }
                }
            }
            print_access(c, &detail.vms).await;
        }
        EnvCmd::Delete { name } => {
            c.delete(&format!("/api/envs/{name}")).await?;
            println!("Environment deleted: {name}");
        }
        EnvCmd::Stop { name } => {
            c.post_action(&format!("/api/envs/{name}/stop")).await?;
            println!("Environment stopped: {name}");
        }
        EnvCmd::Start { name } => {
            c.post_action(&format!("/api/envs/{name}/start")).await?;
            println!("Environment started: {name}");
        }
        EnvCmd::Resize {
            vm_id,
            cpu,
            mem,
            disk,
        } => {
            validate_name(&vm_id, "vm_id").map_err(|e| eg!(e))?;
            let vm: Vm = c
                .post(
                    &format!("/api/vms/{vm_id}/resources"),
                    &VmResources { cpu, mem, disk },
                )
                .await?;
            println!(
                "VM {} updated and stopped: {} vCPU, {} MiB memory, {} MiB root disk",
                vm.id, vm.cpu, vm.mem, vm.options.requested_disk
            );
        }
    }
    Ok(())
}

async fn cmd_backup(c: &Client, action: BackupCmd) -> Result<()> {
    use ttcore::backup::{Action, Request, View};
    let (args, kind, generation, command) = match action {
        BackupCmd::Show { vm_id } => {
            validate_name(&vm_id, "vm_id").map_err(|e| eg!(e))?;
            let view: View = c.get(&format!("/api/vms/{vm_id}/backup")).await?;
            println!("{}", serde_json::to_string_pretty(&view).c(d!())?);
            return Ok(());
        }
        BackupCmd::Create(args) => (args, Action::Create, None, "create"),
        BackupCmd::Delete(args) => (args, Action::Delete, None, "delete"),
        BackupCmd::Restore { args, generation } => {
            (args, Action::Restore, Some(generation), "restore")
        }
    };
    validate_name(&args.vm_id, "vm_id").map_err(|e| eg!(e))?;
    let expected_revision = match args.expected_revision {
        Some(value) => value,
        None => {
            let view: View = c.get(&format!("/api/vms/{}/backup", args.vm_id)).await?;
            if view.vm.backup.busy() {
                return Err(eg!(
                    "backup operation unfinished; use its exact operation ID and expected revision"
                ));
            }
            view.vm.backup.revision
        }
    };
    let request = Request {
        operation_id: args.operation_id.unwrap_or_else(ttcore::backup::token),
        expected_revision,
        action: kind,
        generation,
    };
    request.validate().map_err(|e| eg!(e))?;
    let generation_arg = request
        .generation
        .as_ref()
        .map_or(String::new(), |g| format!(" --generation {g}"));
    eprintln!(
        "Exact retry after an unknown outcome:\n  tt env backup {command} {} --operation-id {} --expected-revision {}{generation_arg}",
        args.vm_id, request.operation_id, request.expected_revision
    );
    if kind == Action::Restore {
        eprintln!(
            "Restoring disk generation {}; the VM stays stopped.",
            request.generation.as_deref().unwrap()
        );
    }
    let view = c.backup(&args.vm_id, &request).await?;
    println!("{}", serde_json::to_string_pretty(&view).c(d!())?);
    Ok(())
}

fn expiry_label(expires_at: u64) -> String {
    if expires_at == 0 {
        return "never (retained until explicit deletion)".into();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if expires_at <= now {
        return "expired; deletion pending".into();
    }
    let remaining = expires_at - now;
    format!(
        "in {}h {}m {}s (deletes disks)",
        remaining / 3600,
        remaining % 3600 / 60,
        remaining % 60
    )
}

async fn print_access(client: &Client, vms: &[Vm]) {
    let hosts: Vec<Host> = match client.get("/api/hosts").await {
        Ok(hosts) => hosts,
        Err(e) => {
            eprintln!("  Cannot resolve host access addresses: {e}");
            vec![]
        }
    };
    for vm in vms {
        if let Some(ssh) = &vm.ssh {
            if ssh.host.is_empty() {
                println!(
                    "  SSH {}: public endpoint not configured; user {}",
                    vm.id, ssh.user
                );
            } else {
                println!(
                    "  SSH {}: ssh -p {} {}@{} ({})",
                    vm.id,
                    ssh.port,
                    ssh.user,
                    ssh.host,
                    if ssh.ready {
                        "SSH ready from agent; external routing must be reachable"
                    } else {
                        "SSH not yet ready from agent"
                    }
                );
            }
        } else if vm.options.ssh.is_some() {
            println!(
                "  SSH {}: initial provisioning incomplete; inspect the VM error",
                vm.id
            );
        }
        if vm.engine != Engine::Docker && !vm.ip.is_empty() {
            for &guest in vm.port_map.keys() {
                println!(
                    "  On agent host {}: {}:{guest} (direct guest TCP)",
                    vm.host_id, vm.ip
                );
            }
        }
        if let Some(host) = hosts.iter().find(|h| h.id == vm.host_id)
            && let Ok(url) = reqwest::Url::parse(&format!("http://{}", host.addr))
            && let Some(addr) = url.host_str()
        {
            for (&guest, &port) in &vm.port_map {
                if guest == 22 && (vm.ssh.is_some() || vm.options.ssh.is_some()) {
                    continue;
                }
                if vm.engine == Engine::Docker {
                    println!("  Access {}: {addr}:{port} -> guest TCP {guest}", vm.id);
                } else if !addr.eq_ignore_ascii_case("localhost")
                    && !addr
                        .trim_matches(['[', ']'])
                        .parse::<std::net::IpAddr>()
                        .is_ok_and(|ip| ip.is_loopback())
                {
                    println!(
                        "  From another machine, if reachable: {addr}:{port} -> {} TCP {guest}",
                        vm.id
                    );
                }
            }
        }
    }
}

async fn cmd_image(c: &Client, action: ImageCmd) -> Result<()> {
    match action {
        ImageCmd::List => {
            let images: Vec<ImageInfo> = c.get("/api/images").await?;
            if images.is_empty() {
                println!("No images available.");
                return Ok(());
            }
            println!("{:<30} {:<12}", "IMAGE", "HOST");
            for img in images {
                println!("{:<30} {:<12}", img.name, img.host_id);
            }
        }
        ImageCmd::Recipes | ImageCmd::Create { .. } => {
            unreachable!("handled before controller connection")
        }
    }
    Ok(())
}

fn resolve_cli_ssh(
    engine: Engine,
    ssh_user: Option<&str>,
    ssh_sudo: bool,
    ssh_keys: &[String],
    guest_config: &ttcore::guest_config::GuestConfig,
) -> std::result::Result<Option<ttcore::ssh::SshOptions>, String> {
    let requested = (ssh_user.is_some() || ssh_sudo).then(|| ttcore::ssh::SshOptions {
        user: ssh_user.unwrap_or("root").to_owned(),
        sudo: ssh_sudo,
    });
    let ssh = ttcore::ssh::resolve_options(engine, requested.as_ref(), ssh_keys)?;
    if guest_config.contains_key(ttcore::ssh::SEED_FILE) {
        return Err("reserved guest configuration filename".into());
    }
    if engine == Engine::Firecracker
        && ssh.is_some()
        && guest_config.len() >= ttcore::guest_config::MAX_FILES
    {
        return Err("guest_config allows at most 31 files when SSH bootstrap adds its seed".into());
    }
    Ok(ssh)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_ssh(args: &[&str]) -> (Engine, Option<Box<str>>, bool, Vec<String>) {
        let cli = Cli::try_parse_from(args).unwrap();
        match cli.cmd {
            Cmd::Env {
                action:
                    EnvCmd::Create {
                        engine,
                        ssh_user,
                        ssh_sudo,
                        ssh_key,
                        ..
                    },
            } => (engine.parse().unwrap(), ssh_user, ssh_sudo, ssh_key),
            _ => panic!("expected env create"),
        }
    }

    #[test]
    fn explicit_ssh_account_or_sudo_requires_a_public_key_and_respects_engine_limits() {
        let empty = ttcore::guest_config::GuestConfig::new();
        for args in [
            &[
                "tt",
                "env",
                "create",
                "demo",
                "-i",
                "alpine-cloud",
                "--ssh-user",
                "alice",
            ][..],
            &[
                "tt",
                "env",
                "create",
                "demo",
                "-i",
                "alpine-cloud",
                "--ssh-sudo",
            ][..],
            &[
                "tt",
                "env",
                "create",
                "demo",
                "-i",
                "alpine-cloud",
                "--ssh-user",
                "root",
            ][..],
        ] {
            let (engine, user, sudo, keys) = parse_ssh(args);
            let err = resolve_cli_ssh(engine, user.as_deref(), sudo, &keys, &empty).unwrap_err();
            assert!(err.contains("public key"), "{args:?}: {err}");
        }

        let (engine, user, sudo, keys) =
            parse_ssh(&["tt", "env", "create", "demo", "-i", "alpine-cloud"]);
        assert_eq!(
            resolve_cli_ssh(engine, user.as_deref(), sudo, &keys, &empty).unwrap(),
            None
        );

        let key = "ssh-ed25519 AAAA test";
        let (engine, user, sudo, keys) = parse_ssh(&[
            "tt",
            "env",
            "create",
            "demo",
            "-i",
            "alpine-cloud",
            "--ssh-key",
            key,
        ]);
        assert_eq!(
            resolve_cli_ssh(engine, user.as_deref(), sudo, &keys, &empty).unwrap(),
            Some(ttcore::ssh::SshOptions {
                user: "root".into(),
                sudo: false,
            })
        );

        let (engine, user, sudo, keys) = parse_ssh(&[
            "tt",
            "env",
            "create",
            "demo",
            "-i",
            "fc-ssh",
            "--engine",
            "firecracker",
            "--ssh-key",
            key,
            "--ssh-user",
            "alice",
            "--ssh-sudo",
        ]);
        assert_eq!(
            resolve_cli_ssh(engine, user.as_deref(), sudo, &keys, &empty).unwrap(),
            Some(ttcore::ssh::SshOptions {
                user: "alice".into(),
                sudo: true,
            })
        );
        let full: ttcore::guest_config::GuestConfig = (0..ttcore::guest_config::MAX_FILES)
            .map(|i| (format!("file-{i}.txt"), String::new()))
            .collect();
        let err = resolve_cli_ssh(engine, user.as_deref(), sudo, &keys, &full).unwrap_err();
        assert!(err.contains("31 files"), "{err}");

        let (engine, user, sudo, keys) = parse_ssh(&[
            "tt",
            "env",
            "create",
            "demo",
            "-i",
            "freebsd-base",
            "--engine",
            "jail",
            "--ssh-key",
            key,
        ]);
        assert_eq!(
            resolve_cli_ssh(engine, user.as_deref(), sudo, &keys, &empty).unwrap(),
            None
        );
        assert!(resolve_cli_ssh(engine, Some("alice"), false, &keys, &empty).is_err());
        assert!(resolve_cli_ssh(engine, None, true, &keys, &empty).is_err());
    }
}
