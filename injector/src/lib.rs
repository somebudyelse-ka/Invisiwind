mod cli;
mod gui;
mod native;

use jni::{errors::Result as JniResult, objects::{JObjectArray, JString}, EnvUnowned};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

pub fn run_with_args(args: Vec<String>) {
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env())
        .init();

    if args.is_empty() {
        gui::start();
    } else {
        cli::start(args);
    }
}

// JNI entrypoint: Java_com_radiantly_Invisiwind_Main_run()
#[allow(non_snake_case)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_radiantly_Invisiwind_Main_run(
    mut env: EnvUnowned<'_>,
    _class: jni::sys::jclass,
    args: jni::sys::jobjectArray,
) -> jni::sys::jint {
    let args = env
        .with_env(|env| -> JniResult<Vec<String>> {
            if args.is_null() {
                return Ok(Vec::new());
            }

            let args_array = unsafe { JObjectArray::<JString>::from_raw(env, args) };
            let len = args_array.len(env)?;
            let mut args = Vec::with_capacity(len);

            for i in 0..len {
                let element = args_array.get_element(env, i)?;
                let arg = element.try_to_string(env)?;
                args.push(arg);
            }

            Ok(args)
        })
        .resolve::<jni::errors::ThrowRuntimeExAndDefault>();

    // Log received args for debugging (visible in the JVM process stderr/stdout)
    eprintln!("JNI received args: {:?}", args);
    run_with_args(args);
    0
}
