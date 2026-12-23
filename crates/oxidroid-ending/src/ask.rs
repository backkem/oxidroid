//! What Android says of how the app's processes ended.

use std::path::Path;

use oxidroid_framework::android::app::{ActivityManager, ApplicationExitInfo};
use oxidroid_framework::android::content::Context;
use oxidroid_framework::java::io::InputStream;
use oxidroid_jni::{ByteArray, Env, Error, Local};

use crate::{Build, End, Last, tell};

/// How many endings are asked for: Android keeps 16 of a package.
const MOST: i32 = 16;
/// How much of one's stacks is read.
const TRACE: usize = 4 * 1024 * 1024;

/// What to tell the user of how the app ended since it last told, if it ended badly
/// ([`tell`](crate::tell)). It asks Android and reads files: not for the main thread.
///
/// # Errors
/// What Android throws.
pub fn last<'l>(
    env: &mut Env<'l>,
    context: &Context,
    dir: &Path,
    build: Build,
    facts: &[String],
) -> Result<Option<Last>, Error<'l>> {
    let ends = ends(env, context)?;
    Ok(tell(dir, build, facts, &ends))
}

fn ends<'l>(env: &mut Env<'l>, context: &Context) -> Result<Vec<End>, Error<'l>> {
    let manager = context
        .get_system_service_class::<ActivityManager>(env)?
        .ok_or_else(|| Error::Null("the activity manager".into()))?;
    let found = manager.get_historical_process_exit_reasons(env, None, 0, MOST)?;
    let mut ends = Vec::new();
    for i in 0..found.size(env)? {
        let end = env.frame(16, |env| {
            let Some(info) = found.get(env, i)? else {
                return Ok(None);
            };
            read(env, &info).map(Some)
        })?;
        ends.extend(end);
    }
    Ok(ends)
}

fn read<'l>(env: &mut Env<'l>, info: &ApplicationExitInfo) -> Result<End, Error<'l>> {
    let description = match info.get_description(env)? {
        Some(words) => words.to_rust(env)?,
        None => String::new(),
    };
    let mut end = End {
        reason: info.get_reason(env)?.into(),
        status: info.get_status(env)?,
        importance: info.get_importance(env)?,
        at_ms: u64::try_from(info.get_timestamp(env)?).unwrap_or(0),
        pid: info.get_pid(env)?,
        description,
        trace: Vec::new(),
    };
    // Its stacks may be gone though the ending is kept: then it is told without them.
    if let Ok(Some(stream)) = info.get_trace_input_stream(env) {
        end.trace = bytes(env, &stream).unwrap_or_default();
    }
    Ok(end)
}

fn bytes<'l>(env: &mut Env<'l>, stream: &InputStream) -> Result<Vec<u8>, Error<'l>> {
    let buffer: Local<'l, ByteArray> = ByteArray::new(env, &[0; 16 * 1024])?;
    let mut all = Vec::new();
    while all.len() < TRACE {
        let read = stream.read(env, Some(&buffer))?;
        let Ok(read) = usize::try_from(read) else {
            break;
        };
        let part = buffer.to_vec(env)?;
        all.extend_from_slice(part.get(..read).unwrap_or(&part));
    }
    stream.close(env)?;
    Ok(all)
}
