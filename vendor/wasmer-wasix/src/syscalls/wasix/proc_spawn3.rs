use super::*;
use crate::syscalls::*;

/// Spawns a new process with pointer-array `args` and `envs`.
#[instrument(
    level = "trace",
    skip_all,
    fields(name = field::Empty, full_path = field::Empty, pid = field::Empty, tid = field::Empty, %args_len),
    ret)]
#[allow(clippy::too_many_arguments)]
pub fn proc_spawn3<M: MemorySize>(
    mut ctx: FunctionEnvMut<'_, WasiEnv>,
    name: WasmPtr<u8, M>,
    name_len: M::Offset,
    args: WasmPtr<WasmPtr<u8, M>, M>,
    args_len: M::Offset,
    envs: WasmPtr<WasmPtr<u8, M>, M>,
    envs_len: M::Offset,
    fd_ops: WasmPtr<ProcSpawnFdOp<M>, M>,
    fd_ops_len: M::Offset,
    signal_actions: WasmPtr<SignalDisposition, M>,
    signal_actions_len: M::Offset,
    search_path: Bool,
    path: WasmPtr<u8, M>,
    path_len: M::Offset,
    ret: WasmPtr<Pid, M>,
) -> Result<Errno, WasiError> {
    WasiEnv::do_pending_operations(&mut ctx)?;

    let memory = unsafe { ctx.data().memory_view(&ctx) };
    let name = unsafe { get_input_str_ok!(&memory, name, name_len) };
    Span::current().record("name", name.as_str());
    let args = wasi_try_ok!(read_string_array(&memory, args, args_len));
    let envs = if envs.is_null() {
        None
    } else {
        let mut vec = vec![];
        for env in wasi_try_ok!(read_string_array(&memory, envs, envs_len)) {
            let (key, value) = wasi_try_ok!(env.split_once('=').ok_or(Errno::Inval));
            vec.push((key.to_string(), value.to_string()));
        }
        Some(vec)
    };

    proc_spawn2_internal(
        ctx,
        name,
        args,
        envs,
        fd_ops,
        fd_ops_len,
        signal_actions,
        signal_actions_len,
        search_path,
        path,
        path_len,
        ret,
    )
}

fn read_string_array<M: MemorySize>(
    memory: &MemoryView,
    ptrs: WasmPtr<WasmPtr<u8, M>, M>,
    len: M::Offset,
) -> Result<Vec<String>, Errno> {
    if ptrs.is_null() {
        return Ok(vec![]);
    }
    let ptrs = ptrs.slice(memory, len).map_err(mem_error_to_wasi)?;
    let mut out = Vec::with_capacity(ptrs.len() as usize);
    for p in ptrs.iter() {
        let p = p.read().map_err(mem_error_to_wasi)?;
        out.push(
            p.read_utf8_string_with_nul(memory)
                .map_err(mem_error_to_wasi)?,
        );
    }
    Ok(out)
}
