# powershell completion for infors
Register-ArgumentCompleter -Native -CommandName 'infors' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $descriptions = @{
        '--version' = 'Print version information and exit'
        '--help' = 'Show this help message and exit'
        '--list-options' = 'Show all available config options and values'
        '--list-modules' = 'List every module name accepted in the layout'
        '--completions' = 'Print shell completions (bash, zsh, fish, powershell, nushell, elvish)'
        '--init' = 'Create the default config file in ~/.config/infors/'
        '--reinit' = 'Reinitialize the config file to defaults'
        '--config' = 'Load configuration from a custom file'
        '--no-config' = 'Ignore config files and use built-in defaults'
        '--donut' = 'Spin the ASCII logo as a 3D donut (Ctrl+C to exit)'
        '--json' = 'Print collected system info as JSON and exit'
        '--timing' = 'Print per-module wall time to stderr'
        '--no-cache' = 'Disable the on-disk cache for this run'
        '--refresh' = 'Ignore cached values and rewrite the cache'
        '--cache-dir' = 'Override the cache directory'
        '--no-color' = 'Disable ANSI colors in the output'
        '--plain' = 'Disable ANSI colors in the output'
        '--theme' = 'Use a color theme, bundled or from the themes dir'
        '--list-themes' = 'List every theme with its source and preview line'
        '--no-theme' = 'Ignore config/CLI themes and use the built-in default'
        '--modules' = 'Build the layout from a module list (comma-separated)'
        '--only' = 'Render only listed modules (comma-separated)'
        '--hide' = 'Hide listed modules (comma-separated)'
        '--ascii_distro' = 'Override detected distro (e.g., ubuntu, arch, arch_small)'
        '--ascii_colors' = 'Override color palette (e.g., 2,7,3 or "distro")'
        '--custom_ascii_path' = 'Use ASCII art from the given file path'
        '--battery-display' = 'Battery output style (off, bar, infobar, barinfo)'
        '--disk-display' = 'Disk output style (info, percentage, infobar, barinfo, bar)'
        '--disk-subtitle' = 'Disk subtitle (name, dir, none, mount)'
        '--disk-path' = 'Limit the disk module to specific mount points'
        '--memory-unit' = 'Force memory unit (kib, mib, gib)'
        '--packages' = 'Package summary verbosity (off, on, tiny)'
        '--package-managers' = 'Package summary verbosity (off, on, tiny)'
        '--uptime' = 'Uptime shorthand (full, tiny, seconds)'
        '--os-age' = 'OS age shorthand (full, tiny, seconds)'
        '--distro-display' = 'Distro detail level (name, name_version, ...)'
        '--color-blocks' = 'Glyph used for color swatches'
        '--cpu-temp-unit' = 'CPU temperature unit (C, F, off)'
        'config' = 'Manage config.jsonc'
        'path' = 'Print the active config path'
        'init' = 'Write the default config if missing'
        'check' = 'Validate the config and report errors'
        'edit' = 'Open the config in $VISUAL/$EDITOR'
        'show' = 'Print the effective merged config'
        'schema' = 'Print the bundled JSON Schema'
        '--shell' = 'Print an export line'
        '--force' = 'Overwrite existing config'
        'cache' = 'Inspect and clear the collector cache'
        'stats' = 'Report what is cached, its size, age, TTL and state'
        'clear' = 'Delete cached entries'
        'prune' = 'Remove expired, corrupt and older-schema entries'
        '--collector' = 'Delete this collector''s entry (repeatable)'
        '--all' = 'Delete every cached entry'
        '--yes' = 'Delete everything without a target'
    }

    $moduleNames = @('titles', 'os', 'distro', 'model', 'kernel', 'os_age', 'uptime', 'packages', 'shell', 'wm', 'de', 'cpu', 'gpu', 'memory', 'disk', 'resolution', 'theme', 'battery', 'song', 'colors', 'swap', 'icons', 'cursor', 'wm_theme', 'local_ip', 'terminal', 'locale', 'timezone', 'board', 'bios', 'boot_mode', 'virtualization', 'gpu_driver', 'battery_time', 'dark_mode', 'load', 'users', 'init', 'display_server', 'wsl', 'font')
    $themeNames = @('default', 'catppuccin-mocha', 'catppuccin-latte', 'gruvbox-dark', 'nord', 'tokyo-night', 'dracula', 'solarized-dark', 'monochrome')
    $shellNames = @('bash', 'zsh', 'fish', 'powershell', 'nushell', 'elvish')
    $configActions = @('path', 'init', 'check', 'edit', 'show', 'schema')
    $configOptions = @('--config', '--no-config', '--shell', '--force')
    $cacheActions = @('stats', 'clear', 'prune')
    $cacheOptions = @('--config', '--no-config', '--cache-dir', '--collector', '--all', '--yes')
    $rootCandidates = @('--version', '--help', '--list-options', '--list-modules', '--completions', '--init', '--reinit', '--config', '--no-config', '--donut', '--json', '--timing', '--no-cache', '--refresh', '--cache-dir', '--no-color', '--plain', '--theme', '--list-themes', '--no-theme', '--modules', '--only', '--hide', '--ascii_distro', '--ascii_colors', '--custom_ascii_path', '--battery-display', '--disk-display', '--disk-subtitle', '--disk-path', '--memory-unit', '--packages', '--package-managers', '--uptime', '--os-age', '--distro-display', '--color-blocks', '--cpu-temp-unit', '--memory-percent', '--no-memory-percent', '--cpu-show-temp', '--no-cpu-show-temp', '--cpu-speed', '--no-cpu-speed', '--cpu-frequency', '--no-cpu-frequency', '--cpu-cores', '--no-cpu-cores', '--cpu-brand', '--no-cpu-brand', '--shell-path', '--no-shell-path', '--shell-version', '--no-shell-version', '--refresh-rate', '--no-refresh-rate', '--de-version', '--no-de-version', 'config', 'cache')

    $words = @($commandAst.CommandElements | ForEach-Object { $_.ToString() })
    $previous = ''
    if ($words.Count -ge 1) { $previous = $words[-1] }
    if ($previous -eq $wordToComplete -and $words.Count -ge 2) { $previous = $words[-2] }

    $candidates = switch ($previous) {
        { $_ -in '--modules', '--only', '--hide' } { $moduleNames; break }
        '--theme' { $themeNames; break }
        '--completions' { $shellNames; break }
        'config' { $configActions; break }
        'cache' { $cacheActions; break }
        default {
            if ($words -contains 'config') { $configOptions }
            elseif ($words -contains 'cache') { $cacheOptions }
            else { $rootCandidates }
        }
    }

    foreach ($candidate in $candidates) {
        if ($candidate -like "$wordToComplete*") {
            $toolTip = $descriptions[$candidate]
            if ($null -eq $toolTip) { $toolTip = $candidate }
            [System.Management.Automation.CompletionResult]::new($candidate, $candidate, 'ParameterName', $toolTip)
        }
    }
}
