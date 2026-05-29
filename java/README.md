Build and run (Windows):

1. Build Rust DLL for Windows (from this repo root):

```bash
# Build payload (utils.dll) and invisiwind.dll for Windows
# Example for x86_64-pc-windows-msvc target on Linux with cross toolchain configured:
# Replace target triple as appropriate.
cargo build -p payload --release --target x86_64-pc-windows-msvc
cargo build -p injector --release --target x86_64-pc-windows-msvc

# The produced DLLs will be in:
# target/<triple>/release/utils.dll
# target/<triple>/release/invisiwind.dll
```

2. Build the executable JAR (requires JDK 21/Maven):

```bash
cd java
mvn -T 1C package
```

3. Copy the Windows DLLs next to the JAR (same directory) or add their folder to `PATH`.

4. Run with JRE 21 on Windows:

```bash
java -jar target/invisiwind-launcher-1.0.0.jar
```

Notes:
- The Java launcher calls the JNI function `Java_com_radiantly_Invisiwind_Main_run` exported by the Rust `invisiwind` DLL.
- You must build the Rust DLLs for Windows since the native code depends on Win32 APIs.
