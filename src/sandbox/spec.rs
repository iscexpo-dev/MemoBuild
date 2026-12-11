use std::collections::HashMap;
use std::path::Path;

use oci_spec::runtime::*;

use crate::sandbox::ResourceLimits;

pub fn build_spec<L: Into<ResourceLimits>>(
    cmd: &str,
    env: &HashMap<String, String>,
    rootfs: &Path,
    limits: L,
    network_enabled: bool,
) -> Spec {
    let limits = limits.into();

    let mut namespaces = vec![
        LinuxNamespaceBuilder::default()
            .typ(LinuxNamespaceType::Pid)
            .build()
            .unwrap(),
        LinuxNamespaceBuilder::default()
            .typ(LinuxNamespaceType::Mount)
            .build()
            .unwrap(),
        LinuxNamespaceBuilder::default()
            .typ(LinuxNamespaceType::Ipc)
            .build()
            .unwrap(),
        LinuxNamespaceBuilder::default()
            .typ(LinuxNamespaceType::Uts)
            .build()
            .unwrap(),
    ];

    if !network_enabled {
        namespaces.push(
            LinuxNamespaceBuilder::default()
                .typ(LinuxNamespaceType::Network)
                .build()
                .unwrap(),
        );
    }

    let process = ProcessBuilder::default()
        .args(vec!["/bin/sh".into(), "-c".into(), cmd.into()])
        .env(
            env.iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>(),
        )
        .cwd("/workspace")
        .terminal(false)
        .build()
        .unwrap();

    let root = RootBuilder::default()
        .path(rootfs.to_path_buf())
        .readonly(false)
        .build()
        .unwrap();

    let mut linux_builder = LinuxBuilder::default().namespaces(namespaces);

    let mut resources = LinuxResources::default();
    let mut has_resources = false;
    if let Some(shares) = limits.cpu_shares {
        let cpu = LinuxCpuBuilder::default().shares(shares).build().unwrap();
        resources.set_cpu(Some(cpu));
        has_resources = true;
    }
    if let Some(memory_mb) = limits.memory_mb {
        let memory = LinuxMemoryBuilder::default()
            .limit((memory_mb as i64) * 1024 * 1024)
            .build()
            .unwrap();
        resources.set_memory(Some(memory));
        has_resources = true;
    }
    if has_resources {
        linux_builder = linux_builder.resources(resources);
    }

    let linux = linux_builder.build().unwrap();

    let mounts = vec![
        MountBuilder::default()
            .destination("/proc")
            .typ("proc")
            .source("proc")
            .build()
            .unwrap(),
        MountBuilder::default()
            .destination("/dev")
            .typ("tmpfs")
            .source("tmpfs")
            .build()
            .unwrap(),
    ];

    SpecBuilder::default()
        .version("1.0.2-dev")
        .process(process)
        .root(root)
        .linux(linux)
        .mounts(mounts)
        .build()
        .unwrap()
}

pub fn build_spec_simple(
    cmd: &str,
    env: &HashMap<String, String>,
    rootfs: &Path,
) -> Spec {
    build_spec(cmd, env, rootfs, ResourceLimits::default(), false)
}
