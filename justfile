set shell := ["zsh", "-cu"]

app_name := "em-sysmon-rs"
service_label := "xyz.mufanc.em.sysmon"
project_dir := invocation_directory()
install_root := home_directory() + "/Library/Application Support/em-sysmon-rs"
install_dir := install_root + "/bin"
binary_path := install_dir + "/" + app_name
plist_path := home_directory() + "/Library/LaunchAgents/" + service_label + ".plist"

default:
	@just --list

build:
	cargo build --release

fmt:
	cargo fmt

check:
	cargo check

clippy:
	cargo clippy --all-targets --all-features

verify:
	cargo fmt --check
	cargo check
	cargo clippy --all-targets --all-features

paths:
	@printf 'binary: %s\nplist:  %s\n' "{{binary_path}}" "{{plist_path}}"

install-service: build
	mkdir -p "{{install_dir}}" "{{home_directory()}}/Library/LaunchAgents"
	cp "target/release/{{app_name}}" "{{binary_path}}"
	printf '%s\n' \
	  '<?xml version="1.0" encoding="UTF-8"?>' \
	  '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">' \
	  '<plist version="1.0">' \
	  '  <dict>' \
	  '    <key>Label</key>' \
	  '    <string>{{service_label}}</string>' \
	  '    <key>ProgramArguments</key>' \
	  '    <array>' \
	  '      <string>{{binary_path}}</string>' \
	  '    </array>' \
	  '    <key>RunAtLoad</key>' \
	  '    <true/>' \
	  '    <key>KeepAlive</key>' \
	  '    <true/>' \
	  '    <key>WorkingDirectory</key>' \
	  '    <string>{{project_dir}}</string>' \
	  '    <key>StandardOutPath</key>' \
	  '    <string>/tmp/em-sysmon-rs.out.log</string>' \
	  '    <key>StandardErrorPath</key>' \
	  '    <string>/tmp/em-sysmon-rs.err.log</string>' \
	  '    <key>EnvironmentVariables</key>' \
	  '    <dict>' \
	  '      <key>RUST_LOG</key>' \
	  '      <string>info</string>' \
	  '    </dict>' \
	  '  </dict>' \
	  '</plist>' > "{{plist_path}}"
	launchctl bootout "gui/$(id -u)" "{{plist_path}}" >/dev/null 2>&1 || true
	launchctl bootstrap "gui/$(id -u)" "{{plist_path}}"
	launchctl kickstart -k "gui/$(id -u)/{{service_label}}"

start-service:
	launchctl bootstrap "gui/$(id -u)" "{{plist_path}}"
	launchctl kickstart -k "gui/$(id -u)/{{service_label}}"

restart-service:
	launchctl kickstart -k "gui/$(id -u)/{{service_label}}"

stop-service:
	launchctl bootout "gui/$(id -u)" "{{plist_path}}"

uninstall-service:
	launchctl bootout "gui/$(id -u)" "{{plist_path}}" >/dev/null 2>&1 || true
	rm -f "{{plist_path}}" "{{binary_path}}"
	rmdir "{{install_dir}}" >/dev/null 2>&1 || true
	rmdir "{{install_root}}" >/dev/null 2>&1 || true

service-status:
	launchctl print "gui/$(id -u)/{{service_label}}"

service-logs:
	tail -f /tmp/em-sysmon-rs.out.log /tmp/em-sysmon-rs.err.log
