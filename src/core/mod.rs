mod data;

use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
    sync::Arc,
    time::{Duration, Instant},
};

use once_cell::sync::OnceCell;
use rayon::prelude::*;

use data::Data;

use crate::{
    cache::{Cache, CacheConfig},
    config::settings,
    modules::{
        desktop::{de::get_de, resolution::get_resolution, theme::get_theme, wm::get_wm},
        enums::{
            BatteryDisplayMode, DiskDisplay, DiskSubtitle, DistroDisplay, MemoryUnit,
            OsAgeShorthand, PackageShorthand, UptimeShorthand,
        },
        info::{
            battery::get_battery, cpu::get_cpu, disk::get_disks, gpu::get_gpus, memory::get_memory,
            os_age::get_os_age, uptime::get_uptime,
        },
        packages::get_packages,
        shell::get_shell,
        song::get_song,
        system::{
            distro::{get_distro, get_logo_id},
            kernel::get_kernel,
            model::get_model,
            os::get_os,
        },
        theme::{self as color_theme, Theme},
        title::get_titles,
        utils::{
            get_ascii_and_colors, get_custom_ascii, get_custom_colors_order, get_distro_colors,
            get_terminal_color,
        },
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ModuleKind {
    Titles,
    Os,
    Distro,
    Model,
    Kernel,
    OsAge,
    Uptime,
    Packages,
    Shell,
    Wm,
    De,
    Cpu,
    Gpu,
    Memory,
    Disk,
    Resolution,
    Theme,
    Battery,
    Song,
    Colors,
    /// One of the small pluggable modules from `modules::extras`.
    Extra(&'static str),
}

impl ModuleKind {
    fn from_field_name(name: &str) -> Option<Self> {
        let normalized = name.trim().to_ascii_lowercase().replace('-', "_");
        match normalized.as_str() {
            "titles" => Some(Self::Titles),
            "os" => Some(Self::Os),
            "distro" => Some(Self::Distro),
            "model" => Some(Self::Model),
            "kernel" => Some(Self::Kernel),
            "os_age" => Some(Self::OsAge),
            "uptime" => Some(Self::Uptime),
            "packages" => Some(Self::Packages),
            "shell" => Some(Self::Shell),
            "wm" => Some(Self::Wm),
            "de" => Some(Self::De),
            "cpu" => Some(Self::Cpu),
            "gpu" => Some(Self::Gpu),
            "memory" => Some(Self::Memory),
            "disk" => Some(Self::Disk),
            "resolution" => Some(Self::Resolution),
            "theme" => Some(Self::Theme),
            "battery" => Some(Self::Battery),
            "song" => Some(Self::Song),
            "colors" => Some(Self::Colors),
            other => crate::modules::extras::find(other).map(|module| Self::Extra(module.name)),
        }
    }

    /// The canonical name used in layouts, timing output and cache entries.
    fn name(&self) -> &'static str {
        match self {
            Self::Titles => "titles",
            Self::Os => "os",
            Self::Distro => "distro",
            Self::Model => "model",
            Self::Kernel => "kernel",
            Self::OsAge => "os_age",
            Self::Uptime => "uptime",
            Self::Packages => "packages",
            Self::Shell => "shell",
            Self::Wm => "wm",
            Self::De => "de",
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::Memory => "memory",
            Self::Disk => "disk",
            Self::Resolution => "resolution",
            Self::Theme => "theme",
            Self::Battery => "battery",
            Self::Song => "song",
            Self::Colors => "colors",
            Self::Extra(name) => name,
        }
    }

    /// Every module name accepted in the `modules` layout, in display order.
    pub fn all_names() -> Vec<&'static str> {
        let mut names = vec![
            "titles",
            "os",
            "distro",
            "model",
            "kernel",
            "os_age",
            "uptime",
            "packages",
            "shell",
            "wm",
            "de",
            "cpu",
            "gpu",
            "memory",
            "disk",
            "resolution",
            "theme",
            "battery",
            "song",
            "colors",
        ];
        names.extend(
            crate::modules::extras::EXTRA_MODULES
                .iter()
                .map(|module| module.name),
        );
        names
    }
}

/// Every module name accepted in the `modules` layout.
pub fn module_names() -> Vec<&'static str> {
    ModuleKind::all_names()
}

/// True when `name` resolves to a built-in module or a registered extra.
pub fn is_known_module(name: &str) -> bool {
    ModuleKind::from_field_name(name).is_some()
}

struct CollectContext {
    flags: settings::Flags,
    cache: Cache,
    wm: OnceCell<Option<String>>,
    wm_from_cache: OnceCell<bool>,
    de: OnceCell<Option<String>>,
}

impl CollectContext {
    fn new(flags: settings::Flags, cache: Cache) -> Self {
        Self {
            flags,
            cache,
            wm: OnceCell::new(),
            wm_from_cache: OnceCell::new(),
            de: OnceCell::new(),
        }
    }

    fn get_wm(&self) -> Option<String> {
        self.wm
            .get_or_init(|| {
                // Scope the entry to the graphical session: a second login or a
                // different DISPLAY must not reuse this WM name.
                let variant = Cache::session_fingerprint();
                let (wm, cached) = self.cache.resolve("wm", &variant, get_wm);
                let _ = self.wm_from_cache.set(cached);
                wm
            })
            .clone()
    }

    fn wm_was_cached(&self) -> bool {
        *self.wm_from_cache.get().unwrap_or(&false)
    }

    fn get_de(&self) -> Option<String> {
        self.de
            .get_or_init(|| {
                let wm = self.get_wm();
                get_de(self.flags.de_version, wm.as_deref())
            })
            .clone()
    }
}

/// Per-module wall time collected for `--timing`.
#[derive(Debug, Clone)]
struct ModuleTiming {
    module: &'static str,
    elapsed: Duration,
    cached: bool,
}

pub struct Core {
    output: String,
    flags: settings::Flags,
    layout: Vec<settings::LayoutItem>,
    logo: settings::Logo,
    theme: Option<&'static Theme>,
    data: Data,
    cache: Cache,
    timing: bool,
}

impl Core {
    /// Creates a new `Core` from explicit flags and layout values.
    pub fn new_with(flags: settings::Flags, layout: Vec<settings::LayoutItem>) -> Self {
        Self {
            output: String::new(),
            flags,
            layout,
            logo: settings::Logo::default(),
            theme: None,
            data: Data::default(),
            cache: Cache::disabled(),
            timing: false,
        }
    }

    /// Attaches the `logo` configuration block.
    pub fn with_logo(mut self, logo: settings::Logo) -> Self {
        self.logo = logo;
        self
    }

    /// Attaches the on-disk cache configuration.
    pub fn with_cache(mut self, config: CacheConfig) -> Self {
        self.cache = Cache::new(config);
        self
    }

    /// Enables the per-module timing table on stderr.
    pub fn with_timing(mut self, timing: bool) -> Self {
        self.timing = timing;
        self
    }

    /// Attaches the resolved color theme. Passing the built-in default theme
    /// leaves every color exactly as it was before themes existed.
    pub fn with_theme(mut self, theme: &'static Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Builds the final colorized layout output using the loaded configuration.
    ///
    /// Each entry in the layout is resolved against the configured flags. Module data is collected
    /// in parallel, cached in `self.data`, and rendered in the configured order so that expensive
    /// lookups overlap without changing how the output is composed.
    ///
    /// # Returns
    ///
    /// A single colorized `String` containing the assembled module output.
    pub fn get_info_layout(&mut self) -> String {
        self.data = self.collect_data_parallel();

        let mut final_output = String::new();

        for item in &self.layout {
            match item {
                settings::LayoutItem::Break(value) => {
                    if value.eq_ignore_ascii_case("break") {
                        final_output.push('\n');
                    } else {
                        final_output.push_str(value);
                        if !value.ends_with('\n') {
                            final_output.push('\n');
                        }
                    }
                }
                settings::LayoutItem::Module(module) => {
                    let Some(raw_field_name) = module.field_name() else {
                        continue;
                    };

                    if module.is_custom() {
                        if let Some(text) = module.format.as_ref().or(module.text.as_ref()) {
                            final_output.push_str(text);
                            if !text.ends_with('\n') {
                                final_output.push('\n');
                            }
                        }
                        continue;
                    }

                    let field_name = raw_field_name.to_ascii_lowercase();
                    let label_storage = module
                        .label()
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| match ModuleKind::from_field_name(&field_name) {
                            Some(ModuleKind::Extra(name)) => crate::modules::extras::find(name)
                                .map(|extra| extra.label.to_string())
                                .unwrap_or_else(|| field_name.clone()),
                            _ => field_name.clone(),
                        });
                    let label = label_storage.as_str();

                    match ModuleKind::from_field_name(&field_name) {
                        Some(ModuleKind::Titles) => {
                            let username = self.data.username.as_deref().unwrap_or("Unknown");
                            let hostname = self.data.hostname.as_deref().unwrap_or("Unknown");
                            let titles_line = format!(
                                "${{title}}{}${{value}} {}${{accent}}@${{value}}{}${{reset}}\n",
                                label, username, hostname,
                            );
                            final_output.push_str(&titles_line);
                        }
                        Some(ModuleKind::Os) => {
                            Self::is_some_add_to_output(label, &self.data.os, &mut final_output);
                        }
                        Some(ModuleKind::Distro) => {
                            Self::is_some_add_to_output(
                                label,
                                &self.data.distro,
                                &mut final_output,
                            );
                        }
                        Some(ModuleKind::Model) => {
                            Self::is_some_add_to_output(label, &self.data.model, &mut final_output);
                        }
                        Some(ModuleKind::Kernel) => {
                            Self::is_some_add_to_output(
                                label,
                                &self.data.kernel,
                                &mut final_output,
                            );
                        }
                        Some(ModuleKind::OsAge) => {
                            Self::is_some_add_to_output(
                                label,
                                &self.data.os_age,
                                &mut final_output,
                            );
                        }
                        Some(ModuleKind::Uptime) => {
                            Self::is_some_add_to_output(
                                label,
                                &self.data.uptime,
                                &mut final_output,
                            );
                        }
                        Some(ModuleKind::Packages) => {
                            Self::is_some_add_to_output(
                                label,
                                &self.data.packages,
                                &mut final_output,
                            );
                        }
                        Some(ModuleKind::Shell) => {
                            Self::is_some_add_to_output(label, &self.data.shell, &mut final_output);
                        }
                        Some(ModuleKind::Wm) => {
                            Self::is_some_add_to_output(label, &self.data.wm, &mut final_output);
                        }
                        Some(ModuleKind::De) => {
                            Self::is_some_add_to_output(label, &self.data.de, &mut final_output);
                        }
                        Some(ModuleKind::Cpu) => {
                            Self::is_some_add_to_output(label, &self.data.cpu, &mut final_output);
                        }
                        Some(ModuleKind::Gpu) => match self.data.gpu.as_ref() {
                            Some(gpus) if gpus.is_empty() => {
                                let line =
                                    format!("${{label}}{} ${{value}}{}\n", label, "No GPU found");
                                final_output.push_str(&line);
                            }
                            Some(gpus) if gpus.len() == 1 => {
                                let line = format!("${{label}}{} ${{value}}{}\n", label, gpus[0]);
                                final_output.push_str(&line);
                            }
                            Some(gpus) => {
                                for gpu in gpus {
                                    let line = format!("${{label}}{} ${{value}}{}\n", label, gpu);
                                    final_output.push_str(&line);
                                }
                            }
                            None => Self::push_unknown(label, &mut final_output),
                        },
                        Some(ModuleKind::Memory) => {
                            Self::is_some_add_to_output(
                                label,
                                &self.data.memory,
                                &mut final_output,
                            );
                        }
                        Some(ModuleKind::Disk) => match self.data.disk.as_ref() {
                            Some(disks) => {
                                if disks.is_empty() {
                                    let line = format!(
                                        "${{label}}{} ${{value}}{}\n",
                                        label, "No disks found"
                                    );
                                    final_output.push_str(&line);
                                } else {
                                    for (name, summary) in disks {
                                        let line = format!(
                                            "${{label}}{} {} ${{value}}{}\n",
                                            label, name, summary
                                        );
                                        final_output.push_str(&line);
                                    }
                                }
                            }
                            None => {
                                let line =
                                    format!("${{label}}{} ${{value}}{}\n", label, "No disks found");
                                final_output.push_str(&line);
                            }
                        },
                        Some(ModuleKind::Resolution) => {
                            Self::is_some_add_to_output(
                                label,
                                &self.data.resolution,
                                &mut final_output,
                            );
                        }
                        Some(ModuleKind::Theme) => {
                            Self::is_some_add_to_output(label, &self.data.theme, &mut final_output);
                        }
                        Some(ModuleKind::Battery) => match self.data.battery.as_ref() {
                            Some(batteries) if batteries.is_empty() => {
                                let line = format!(
                                    "${{label}}{} ${{value}}{}\n",
                                    label, "No Battery found"
                                );
                                final_output.push_str(&line);
                            }
                            Some(batteries) if batteries.len() == 1 => {
                                let line =
                                    format!("${{label}}{} ${{value}}{}\n", label, batteries[0]);
                                final_output.push_str(&line);
                            }
                            Some(batteries) => {
                                for (index, battery) in batteries.iter().enumerate() {
                                    let line = format!(
                                        "${{label}}{} {}: ${{value}}{}\n",
                                        label, index, battery
                                    );
                                    final_output.push_str(&line);
                                }
                            }
                            None => {
                                let line = format!(
                                    "${{label}}{} ${{value}}{}\n",
                                    label, "No Battery found"
                                );
                                final_output.push_str(&line);
                            }
                        },
                        Some(ModuleKind::Song) => {
                            if let Some(music) = self.data.song.as_ref() {
                                let line = format!(
                                    "${{label}}Playing${{value}}\n    {}\n    {}\n",
                                    music.title, music.artist
                                );
                                final_output.push_str(&line);
                            }
                        }
                        Some(ModuleKind::Colors) => {
                            Self::is_some_add_to_output(
                                label,
                                &self.data.colors,
                                &mut final_output,
                            );
                        }
                        Some(ModuleKind::Extra(name)) => {
                            let value = self.data.extras.get(name).cloned().flatten();
                            Self::is_some_add_to_output(label, &value, &mut final_output);
                        }
                        None => {
                            let fallback_line =
                                format!("${{label}}{} ${{value}}{}\n", label, field_name);
                            final_output.push_str(&fallback_line);
                        }
                    }
                }
            }
        }

        self.output = final_output.clone();
        self.output.clone()
    }

    fn collect_data_parallel(&mut self) -> Data {
        let mut required = HashSet::new();

        for item in &self.layout {
            if let settings::LayoutItem::Module(module) = item {
                if module.is_custom() {
                    continue;
                }

                if let Some(field_name) = module.field_name()
                    && let Some(kind) = ModuleKind::from_field_name(field_name)
                {
                    required.insert(kind);
                }
            }
        }

        if required.is_empty() {
            return Data::default();
        }

        let context = Arc::new(CollectContext::new(self.flags.clone(), self.cache.clone()));
        let modules: Vec<_> = required.into_iter().collect();
        let timing = self.timing;
        let collect_start = timing.then(Instant::now);

        let results: Vec<(ModuleKind, Data, bool, Duration)> = modules
            .into_par_iter()
            .map(|kind| {
                let start = Instant::now();
                let (data, cached) = Self::collect_module_data(kind, context.clone());
                let elapsed = if timing {
                    start.elapsed()
                } else {
                    Duration::ZERO
                };
                (kind, data, cached, elapsed)
            })
            .collect();

        // Merge in the canonical module order so the outcome never depends on
        // which parallel task happened to finish first.
        let names = ModuleKind::all_names();
        let mut results = results;
        results.sort_by_key(|(kind, ..)| {
            names
                .iter()
                .position(|name| *name == kind.name())
                .unwrap_or(usize::MAX)
        });

        if timing {
            let total = collect_start
                .map(|start| start.elapsed())
                .unwrap_or_default();
            let timings: Vec<ModuleTiming> = results
                .iter()
                .map(|(kind, _, cached, elapsed)| ModuleTiming {
                    module: kind.name(),
                    elapsed: *elapsed,
                    cached: *cached,
                })
                .collect();
            print_timings(&timings, total);
        }

        let mut data = Data::default();
        for (_, update, ..) in results {
            Self::merge_data(&mut data, update);
        }

        data
    }

    fn collect_module_data(kind: ModuleKind, context: Arc<CollectContext>) -> (Data, bool) {
        let mut data = Data::default();
        let mut from_cache = false;
        let flags = &context.flags;

        match kind {
            ModuleKind::Titles => {
                let (user, host) = get_titles(true);
                data.username = Some(user);
                data.hostname = Some(host);
            }
            ModuleKind::Os => {
                data.os = Some(get_os());
            }
            ModuleKind::Distro => {
                let display = DistroDisplay::from_str(&flags.distro_display)
                    .unwrap_or(DistroDisplay::NameModelVersionArch);
                data.distro = Some(get_distro(display));
            }
            ModuleKind::Model => {
                data.model = get_model();
            }
            ModuleKind::Kernel => {
                data.kernel = get_kernel();
            }
            ModuleKind::OsAge => {
                let os_age = get_os_age(
                    OsAgeShorthand::from_str(&flags.os_age_shorthand)
                        .unwrap_or(OsAgeShorthand::Tiny),
                );
                data.os_age = os_age;
            }
            ModuleKind::Uptime => {
                let uptime = get_uptime(
                    UptimeShorthand::from_str(&flags.uptime_shorthand)
                        .unwrap_or(UptimeShorthand::Full),
                );
                data.uptime = uptime;
            }
            ModuleKind::Packages => {
                let shorthand = PackageShorthand::from_str(&flags.package_managers)
                    .unwrap_or(PackageShorthand::On);
                let variant = match shorthand {
                    PackageShorthand::Off => "off",
                    PackageShorthand::On => "on",
                    PackageShorthand::Tiny => "tiny",
                };
                let (packages, cached) = context
                    .cache
                    .resolve("packages", variant, || get_packages(shorthand));
                data.packages = packages;
                from_cache = cached;
            }
            ModuleKind::Shell => {
                data.shell = get_shell(flags.shell_path, flags.shell_version);
            }
            ModuleKind::Wm => {
                data.wm = context.get_wm();
                from_cache = context.wm_was_cached();
            }
            ModuleKind::De => {
                data.wm = context.get_wm();
                data.de = context.get_de();
            }
            ModuleKind::Cpu => {
                data.cpu = get_cpu(
                    flags.cpu_brand,
                    flags.cpu_frequency,
                    flags.cpu_cores,
                    flags.cpu_show_temp,
                    flags.cpu_speed,
                    match flags.cpu_temp {
                        'f' | 'F' => Some('F'),
                        'c' | 'C' => Some('C'),
                        _ => None,
                    },
                );
            }
            ModuleKind::Gpu => {
                data.gpu = Some(get_gpus());
            }
            ModuleKind::Memory => {
                data.memory = get_memory(
                    flags.memory_percent,
                    MemoryUnit::from_str(flags.memory_unit.as_str()).unwrap_or(MemoryUnit::MiB),
                );
            }
            ModuleKind::Disk => {
                let paths: Option<Vec<&str>> = if flags.disk_paths.is_empty() {
                    None
                } else {
                    Some(flags.disk_paths.iter().map(String::as_str).collect())
                };
                data.disk = get_disks(
                    DiskSubtitle::from_str(flags.disk_subtitle.as_str())
                        .unwrap_or(DiskSubtitle::Dir),
                    DiskDisplay::from_str(flags.disk_display.as_str())
                        .unwrap_or(DiskDisplay::InfoBar),
                    paths,
                );
            }
            ModuleKind::Resolution => {
                data.resolution = get_resolution(flags.refresh_rate);
            }
            ModuleKind::Theme => {
                let de = context.get_de();
                data.de = de.clone();
                // Key on the DE *and* the session: `get_theme` only reports a
                // theme when a display is present, so a headless run must never
                // hit a graphical session's entry.
                let variant = format!(
                    "de={};{}",
                    de.as_deref().unwrap_or("").to_ascii_lowercase(),
                    Cache::session_fingerprint()
                );
                let (theme, cached) = context
                    .cache
                    .resolve("theme", &variant, || get_theme(de.as_deref()));
                data.theme = theme;
                from_cache = cached;
            }
            ModuleKind::Battery => {
                let mode = BatteryDisplayMode::from_str(flags.battery_display.as_str())
                    .unwrap_or(BatteryDisplayMode::BarInfo);
                let batteries = get_battery(mode);
                data.battery = Some(batteries);
            }
            ModuleKind::Song => {
                data.song = get_song();
            }
            ModuleKind::Colors => {
                let color_blocks = if flags.color_blocks.is_empty() {
                    "●"
                } else {
                    flags.color_blocks.as_str()
                };
                let colors = get_terminal_color(color_blocks);
                data.colors = Some(colors);
            }
            ModuleKind::Extra(name) => {
                if let Some(extra) = crate::modules::extras::find(name) {
                    let value = if crate::modules::extras::CACHED_EXTRAS.contains(&extra.name) {
                        let (value, cached) = context.cache.resolve(extra.name, "", extra.collect);
                        from_cache = cached;
                        value
                    } else {
                        (extra.collect)()
                    };
                    data.extras.insert(extra.name.to_string(), value);
                }
            }
        }

        (data, from_cache)
    }

    fn merge_data(target: &mut Data, update: Data) {
        if let Some(username) = update.username {
            target.username = Some(username);
        }
        if let Some(hostname) = update.hostname {
            target.hostname = Some(hostname);
        }
        if let Some(os) = update.os {
            target.os = Some(os);
        }
        if let Some(distro) = update.distro {
            target.distro = Some(distro);
        }
        if let Some(model) = update.model {
            target.model = Some(model);
        }
        if let Some(kernel) = update.kernel {
            target.kernel = Some(kernel);
        }
        if let Some(os_age) = update.os_age {
            target.os_age = Some(os_age);
        }
        if let Some(uptime) = update.uptime {
            target.uptime = Some(uptime);
        }
        if let Some(packages) = update.packages {
            target.packages = Some(packages);
        }
        if let Some(shell) = update.shell {
            target.shell = Some(shell);
        }
        if let Some(wm) = update.wm {
            target.wm = Some(wm);
        }
        if let Some(de) = update.de {
            target.de = Some(de);
        }
        if let Some(cpu) = update.cpu {
            target.cpu = Some(cpu);
        }
        if let Some(gpu) = update.gpu {
            target.gpu = Some(gpu);
        }
        if let Some(memory) = update.memory {
            target.memory = Some(memory);
        }
        if let Some(disk) = update.disk {
            target.disk = Some(disk);
        }
        if let Some(resolution) = update.resolution {
            target.resolution = Some(resolution);
        }
        if let Some(theme) = update.theme {
            target.theme = Some(theme);
        }
        if let Some(battery) = update.battery {
            target.battery = Some(battery);
        }
        if let Some(song) = update.song {
            target.song = Some(song);
        }
        if let Some(colors) = update.colors {
            target.colors = Some(colors);
        }
        target.extras.extend(update.extras);
    }

    fn push_unknown(label: &str, output: &mut String) {
        output.push_str(format!("${{label}}{} ${{value}}{}\n", label, "Unknown").as_str());
    }

    /// Collects the configured modules and returns them as pretty JSON.
    pub fn get_json(&mut self) -> Result<String, String> {
        self.data = self.collect_data_parallel();
        serde_json::to_string_pretty(&self.data).map_err(|err| err.to_string())
    }

    pub fn get_ascii_and_colors(&mut self) -> (String, HashMap<&str, &str>) {
        let custom_ascii_path = {
            let path = self.flags.custom_ascii_path.trim();
            if !path.is_empty() {
                Some(path)
            } else if self.logo.logo_type.as_deref() == Some("file") {
                self.logo
                    .source
                    .as_deref()
                    .map(str::trim)
                    .filter(|path| !path.is_empty())
            } else {
                None
            }
        };

        let ascii_color_value = {
            let value = self.flags.ascii_colors.trim();
            if value.is_empty() { "distro" } else { value }
        };

        let ascii_distro_value = {
            let value = self.flags.ascii_distro.trim();
            if value.is_empty() { "distro" } else { value }
        };

        let resolved_distro = match ascii_distro_value {
            "auto" => get_logo_id().to_string(),
            "auto_small" => format!("{}_small", get_logo_id()),
            other => other.to_string(),
        };

        // Load ASCII Art
        let raw_ascii_art = custom_ascii_path
            .map(get_custom_ascii)
            .unwrap_or_else(|| get_ascii_and_colors(&resolved_distro));

        // Load Colors. An explicit `ascii_colors` value always wins; with the
        // default "distro" setting the theme supplies the ASCII palette.
        let mut distro_colors = if &resolved_distro == "off" {
            get_distro_colors(get_logo_id())
        } else {
            match ascii_color_value {
                "distro" => get_distro_colors(&resolved_distro),
                other => get_custom_colors_order(other),
            }
        };

        if ascii_color_value == "distro"
            && let Some(theme) = self.theme
        {
            let themed = color_theme::ascii_palette(theme);
            if !themed.is_empty() {
                distro_colors = themed;
            }
        }

        // Semantic roles let the layout follow the theme without touching the
        // `c1`..`c16` slots the ASCII art relies on.
        color_theme::with_roles(&mut distro_colors);
        if let Some(theme) = self.theme {
            color_theme::apply(&mut distro_colors, theme);
        }

        (raw_ascii_art, distro_colors)
    }

    /// If the given `data` is `Some`, it will be added to `output` with the given `label`.
    /// If `data` is `None`, it will add a line to `output` with the label and the value "Unknown".
    fn is_some_add_to_output(label: &str, data: &Option<String>, output: &mut String) {
        match data {
            Some(d) => {
                output.push_str(format!("${{label}}{} ${{value}}{}\n", label, d).as_str());
            }
            None => {
                output.push_str(format!("${{label}}{} ${{value}}{}\n", label, "Unknown").as_str());
            }
        }
    }
}

/// Prints the `--timing` table to stderr so stdout (including `--json`) stays
/// clean for pipes and scripts.
fn print_timings(timings: &[ModuleTiming], total: Duration) {
    eprintln!("{:<16} {:>10} {:>7}", "Module", "Time (ms)", "Cached");
    for timing in timings {
        eprintln!(
            "{:<16} {:>10.2} {:>7}",
            timing.module,
            timing.elapsed.as_secs_f64() * 1000.0,
            if timing.cached { "yes" } else { "no" }
        );
    }
    eprintln!("{:<16} {:>10.2}", "total", total.as_secs_f64() * 1000.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::{CacheConfig, default_ttl_map};
    use crate::config::settings::ModuleEntry;
    use crate::test_utils::EnvLock;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Serializes with the other tests that mutate session-related environment
    /// variables, so live collectors see a stable DISPLAY/WAYLAND context.
    fn session_env_lock() -> EnvLock {
        EnvLock::acquire(&[
            "DISPLAY",
            "WAYLAND_DISPLAY",
            "XDG_RUNTIME_DIR",
            "XDG_SESSION_ID",
            "XDG_SESSION_TYPE",
            "DESKTOP_SESSION",
            "XDG_CURRENT_DESKTOP",
        ])
    }

    fn temp_dir(label: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("infors_core_{label}_{unique}"))
    }

    fn layout_for(names: &[&str]) -> Vec<settings::LayoutItem> {
        names
            .iter()
            .map(|name| {
                settings::LayoutItem::Module(ModuleEntry {
                    module_type: Some((*name).to_string()),
                    ..Default::default()
                })
            })
            .collect()
    }

    fn cache_config(dir: &Path) -> CacheConfig {
        CacheConfig {
            enabled: true,
            refresh: false,
            dir: Some(dir.to_path_buf()),
            ttl_seconds: default_ttl_map(),
            ..CacheConfig::default()
        }
    }

    #[test]
    fn json_is_byte_identical_cold_and_warm() {
        let _env = session_env_lock();
        let dir = temp_dir("json_identical");
        let layout = layout_for(&["packages", "wm", "theme"]);

        let mut cold = Core::new_with(settings::Flags::default(), layout.clone())
            .with_cache(cache_config(&dir));
        let cold_json = cold.get_json().unwrap();

        let written: Vec<String> = fs::read_dir(&dir)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        for name in &written {
            assert!(
                matches!(name.as_str(), "packages.json" | "wm.json" | "theme.json"),
                "unexpected cache file: {name}"
            );
        }

        let mut warm =
            Core::new_with(settings::Flags::default(), layout).with_cache(cache_config(&dir));
        let warm_json = warm.get_json().unwrap();

        assert_eq!(cold_json, warm_json);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn json_shape_is_unchanged_by_timing() {
        let _env = session_env_lock();
        let dir = temp_dir("timing_json");
        let mut core_ = Core::new_with(
            settings::Flags::default(),
            layout_for(&["distro", "kernel", "memory"]),
        )
        .with_cache(cache_config(&dir))
        .with_timing(true);

        let json = core_.get_json().unwrap();
        assert!(json.trim_start().starts_with('{'));
        assert!(json.contains("\"distro\""));
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn dynamic_modules_never_write_cache_files() {
        let _env = session_env_lock();
        let dir = temp_dir("dynamic_modules");
        let mut core_ = Core::new_with(
            settings::Flags::default(),
            layout_for(&["uptime", "memory", "disk", "song", "battery"]),
        )
        .with_cache(cache_config(&dir));

        core_.get_json().unwrap();

        for name in ["uptime", "memory", "disk", "song", "battery"] {
            assert!(
                !dir.join(format!("{name}.json")).exists(),
                "{name} must never be cached"
            );
        }
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn corrupt_cache_file_does_not_break_collection() {
        let _env = session_env_lock();
        let dir = temp_dir("corrupt_core");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("packages.json"), b"\x00\x01garbage").unwrap();

        let mut core_ = Core::new_with(settings::Flags::default(), layout_for(&["packages"]))
            .with_cache(cache_config(&dir));
        let json = core_.get_json().unwrap();
        assert!(json.contains("\"packages\""));

        fs::remove_dir_all(dir).unwrap();
    }
}
