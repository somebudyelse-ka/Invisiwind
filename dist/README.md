Dist contents and how to build artifacts

This `dist/` folder is intentionally created by the build helper but may not contain compiled binaries when cross-compilation is not available in the environment.

What should be inside after a successful build
- `invisiwind.dll` (Rust injector crate built as `cdylib`)
- `utils.dll` (payload crate built as `cdylib`)
- `invisiwind-launcher-1.0.0.jar` (executable Java JAR)

Build steps (recommended; run on a Windows machine or CI with Windows runner):

1) On Windows (MSVC) with Rust toolchain installed:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build -p payload --release --target x86_64-pc-windows-msvc
cargo build -p injector --release --target x86_64-pc-windows-msvc
```

2) Build the Java JAR (requires JDK 21 + Maven):

```bash
cd java
mvn -T 1C package
cd ..
```

3) Copy artifacts into `dist/` (on Windows):

```powershell
mkdir dist
copy "target\x86_64-pc-windows-msvc\release\utils.dll" dist\
copy "target\x86_64-pc-windows-msvc\release\invisiwind.dll" dist\
copy "java\target\invisiwind-launcher-1.0.0.jar" dist\
```

Quick CI suggestion (GitHub Actions) — use a Windows runner to produce DLLs and push artifacts.

If you want, I can add a script and a GitHub Actions workflow to build and attach these artifacts automatically.