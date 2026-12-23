# elvish completion for infors
var infors-options = ['--version' '--help' '--list-options' '--list-modules' '--completions' '--init' '--reinit' '--config' '--no-config' '--donut' '--json' '--timing' '--no-cache' '--refresh' '--cache-dir' '--no-color' '--plain' '--theme' '--list-themes' '--no-theme' '--modules' '--only' '--hide' '--ascii_distro' '--ascii_colors' '--custom_ascii_path' '--battery-display' '--disk-display' '--disk-subtitle' '--disk-path' '--memory-unit' '--packages' '--package-managers' '--uptime' '--os-age' '--distro-display' '--color-blocks' '--cpu-temp-unit' '--memory-percent' '--no-memory-percent' '--cpu-show-temp' '--no-cpu-show-temp' '--cpu-speed' '--no-cpu-speed' '--cpu-frequency' '--no-cpu-frequency' '--cpu-cores' '--no-cpu-cores' '--cpu-brand' '--no-cpu-brand' '--shell-path' '--no-shell-path' '--shell-version' '--no-shell-version' '--refresh-rate' '--no-refresh-rate' '--de-version' '--no-de-version' 'config' 'path' 'init' 'check' 'edit' 'show' 'schema' '--shell' '--force' 'cache' 'stats' 'clear' 'prune' '--collector' '--all' '--yes']
var infors-modules = ['titles' 'os' 'distro' 'model' 'kernel' 'os_age' 'uptime' 'packages' 'shell' 'wm' 'de' 'cpu' 'gpu' 'memory' 'disk' 'resolution' 'theme' 'battery' 'song' 'colors' 'swap' 'icons' 'cursor' 'wm_theme' 'local_ip' 'terminal' 'locale' 'timezone' 'board' 'bios' 'boot_mode' 'virtualization' 'gpu_driver' 'battery_time' 'dark_mode' 'load' 'users' 'init' 'display_server' 'wsl' 'font']
var infors-themes = ['default' 'catppuccin-mocha' 'catppuccin-latte' 'gruvbox-dark' 'nord' 'tokyo-night' 'dracula' 'solarized-dark' 'monochrome']
var infors-shells = ['bash' 'zsh' 'fish' 'powershell' 'nushell' 'elvish']
var infors-actions = ['path' 'init' 'check' 'edit' 'show' 'schema']
var infors-cache-actions = ['stats' 'clear' 'prune']
var infors-config-options = ['--config' '--no-config' '--shell' '--force']
var infors-cache-options = ['--config' '--no-config' '--cache-dir' '--collector' '--all' '--yes']
var infors-value-flags = ['--modules' '--only' '--hide']

set edit:completion:arg-completer[infors] = {|@words|
    use str
    var last = $words[-1]
    var previous = ''
    if (> (count $words) 1) { set previous = $words[-2] }

    var candidates = $infors-options
    if (has-value $infors-value-flags $previous) {
        set candidates = $infors-modules
    } elif (eq $previous '--theme') {
        set candidates = $infors-themes
    } elif (eq $previous '--completions') {
        set candidates = $infors-shells
    } elif (eq $previous 'config') {
        set candidates = $infors-actions
    } elif (has-value $words 'config') {
        set candidates = $infors-config-options
    }

    each {|candidate| if (str:has-prefix $candidate $last) { put $candidate } } $candidates
}
