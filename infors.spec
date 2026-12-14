Name:           infors
Version:        2.1.0
Release:        1%{?dist}
Summary:        a modern, minimal, and the fastest system info tool, written in Rust.

License:        MIT
URL:            https://github.com/Unanimous-Inc/infors
Source0:        %{url}/archive/refs/tags/v%{version}.tar.gz
BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  rust-packaging
BuildRequires:  libX11-devel
BuildRequires:  libXrandr-devel


%description
infors is a fast and modern Neofetch alternative written in Rust,
displaying minimal yet useful system information, fully customizable.

%prep
%autosetup -n infors-%{version}

%build
# Release build
cargo build --release

%install
# Install binary
install -Dm0755 target/release/infors %{buildroot}%{_bindir}/infors

# Install man page
install -Dm0644 infors.1 %{buildroot}%{_mandir}/man1/infors.1
gzip -9n %{buildroot}%{_mandir}/man1/infors.1


%files
%license LICENSE
%doc README.md
%{_bindir}/infors
%{_mandir}/man1/infors.1.gz

%changelog
* Mon Dec 14 2026 ArtificialXDev <shahzain@ArtificialX.Dev> - 2.1.0-1
- Bundled color themes with --theme/--list-themes, user-defined theme files, the infors config
  subcommands, an optional collector cache with --timing, wider distro coverage, and macOS/FreeBSD

* Sat Dec 12 2026 ArtificialXDev <shahzain@ArtificialX.Dev> - 2.0.0-1
- v2 release: JSON output, 20+ extra modules, donut mode, multi-mount disks
- JSON Schema, CI workflow and refreshed dependencies

* Fri Dec 11 2026 ArtificialXDev <shahzain@ArtificialX.Dev> - 1.1.0-1
- JSON output, JSON Schema, shell completions and --modules/--list-modules
- 20+ extra info modules, multi-mount disk reporting and --disk-path
- Config validation, logo source/padding support and dependency updates
- --donut easter egg

* Sat Oct 25 2025 ArtificialXDev <shahzain@ArtificialX.Dev> - 1.0.4-1
- Initial COPR release
