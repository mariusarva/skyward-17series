# harness：两个缺失模块的重建版

`patches/` 里的快照补丁引用了 `crate::blobs::*`、`mod crypto_note;`，但从不包含这两个文件。
本目录是按调用点与补丁删除行重建的实现，**只用于让补丁能编译、验证判据逻辑**，
不是作者原版，不得据此发布官方镜像。

- `blobs.rs` → `crates/skyward-crypto/src/blobs.rs`
  - `sibling(id, step)`：handle 是 u64 十六进制，按 ±1 取兄弟（top bit 置位的 handle 不会溢出）
  - `choose(dir, ids, recorded, weaver_first)`：优先手机记录的那份，其次唯一一份，
    再按 weaver_first 选 `.weaver` 或 `.secdis`+`.pwd`
- `crypto_note.rs` → `crates/skyward/src/crypto_note.rs`
  - `note(&str)` 进内存环形缓冲 + 追加 `/mnt/vendor/persist/skyward/logs/live/crypto.log`
  - `write(&str)` 记一条 data 分区结论

## 限制

- 混合树仍有 40 个 `.rej`（补丁基准是作者私有树），被拒绝的文件保持上游原版，
  所以编出的二进制是「上游 + 已应用改动」的混合体，行为不等同官方版。
- 本地无法编 Android 目标（宿主是 aarch64，官方 NDK 无该架构）；由 `.github/workflows/harness.yml` 在 x86_64 runner 上编。
