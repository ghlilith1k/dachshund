install:
	@echo "Dachshund v0.0.1-alpha, (C) 2026 ghlilith1k"
	@echo "see https://github.com/ghlilith1k/dachshund for details"
	@echo "running on:"
	@uname -o
	@echo "compiling and installing Dachshund v0.0.1-alpha"
	@echo "please wait..."
	@cargo build --release --target-dir build
	@sudo mkdir -p /usr/local/bin
	@sudo install -m 755 build/release/dachshund /usr/local/bin/dachshund
	@echo "Dachshund installed at /usr/local/bin/dachshund"