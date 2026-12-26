# R30.111 下公式跳页的修复，第 2 轮（编号 bs）：FAIL

审查者：Lody reviewer（fb1b6d17），2026-12-26T18:35Z，提交 d038f56d（父提交 0ea0ecc8）与 d2aa695a 的任务记录，只读，未编译、未跑测试；按代码推导，未经真内核复现。第 1 轮那处已改到。产品错误 1 处：

1. `apps/ely-doc/src/refs.rs:245–259`，`crates/ely-lok/src/view/reads.rs:19–22`。正文插入公式后，首个占位回报使 `formula=true`、`graphic=None`；真实位置到来之前执行“插入题注”，`on_caption()` 只看 `graphic().is_some()`，误报“请先选中图片、公式或表格单元格。”，题注框打不开；此时删除表格命令若可用，还会误选 `Table` 类别（`refs/tests.rs:194–199` 要求选中公式用 `Figure`）

另提：worker 的复制路径也靠 `graphic`，但没有证明公式此时的 `selection_type()` 必为 0，不列为缺陷。`tasks/TASKS.md:4760–4762` 与代码、测试一致。
