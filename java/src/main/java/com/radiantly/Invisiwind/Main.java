package com.radiantly.Invisiwind;

public class Main {
    // Declare native method that receives the launcher args.
    public static native int run(String[] args);

    public static void main(String[] args) {
        // Print launcher args for debugging before attempting to load native library
        System.err.println("Launcher args: " + java.util.Arrays.toString(args));

        try {
            System.loadLibrary("invisiwind");
        } catch (UnsatisfiedLinkError e) {
            System.err.println("Native library load failed: " + e);
            // Continue or exit depending on whether you want fallback behavior
            System.exit(1);
        }

        // Call into the Rust DLL which will start the GUI or CLI depending on provided args.
        int rc = run(args);
        System.exit(rc);
    }
}
