//! Target spec for MCS-51 (8051) bare-metal.
//!
//! Targets the `mcs51-unknown-none-elf` triple, matching the LLVM backend
//! developed at <https://github.com/elizabethshirley/llvm-project/tree/feat/mcs51-backend>.
//!
//! # Tier 3 target
//! This target is Tier 3 per the [Rust target policy].
//! It is maintained on a best-effort basis.
//!
//! [Rust target policy]: https://doc.rust-lang.org/rustc/target-tier-policy.html

use crate::spec::{
    Arch, Cc, LinkerFlavor, PanicStrategy, RelocModel, Target, TargetMetadata, TargetOptions,
};

pub(crate) fn target() -> Target {
    Target {
        llvm_target: "mcs51-unknown-none-elf".into(),
        metadata: TargetMetadata {
            description: Some("MCS-51 (8051) bare-metal".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(false),
        },
        pointer_width: 16,
        data_layout: "e-m:e-p:16:8-i8:8-i16:8-i32:8-i64:8-f32:8-f64:8-n8:16-a:8".into(),
        arch: Arch::Mcs51,

        options: TargetOptions {
            c_int_width: 16,
            exe_suffix: ".elf".into(),
            linker: Some("sdcc".into()),
            linker_flavor: LinkerFlavor::Unix(Cc::Yes),
            max_atomic_width: Some(0),
            atomic_cas: false,
            panic_strategy: PanicStrategy::Abort,
            relocation_model: RelocModel::Static,
            emit_debug_gdb_scripts: false,
            eh_frame_header: false,
            ..Default::default()
        },
    }
}
