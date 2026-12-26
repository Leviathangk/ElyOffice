# R30.46 第 1 轮（编号 br）：FAIL

审查者：Lody reviewer，2026-12-26T12:04Z，提交 d895232b（父提交 3ae9e3f8），只读，未编译、未跑测试。产品错误 5 处、说明错误 1 处、测试证据不符 1 处：

1. 产品错误：`latex.rs:366–376、394–410、455–466、604–631`，`refs/formula.rs:128–130`。`x^{x^{…}}` 每层的上下标译两遍（`bracketed()` 先译再判是不是括号，`item()` 再译），25 层约 3355 万次；对话框绘制时同步翻译，界面会长时间不响应。
2. 产品错误：`latex.rs:272–278、341–379`，`refs/formula.rs:60–67`。1200 个 `a` 连加不增加 `depth`，内核 `parse5.cxx:1347–1364` 建成递归树，`node.cxx:209–212` 过 1024 层抛 `std::range_error`；`.uno:InsertObjectStarMath` 只接 `uno::Exception`，引擎有退出的风险。
3. 产品错误：`latex.rs:604–631`。`\sum_{i=1}^{n} -x` 译成 `sum from {i = 1} to {n} - x`，内核以 `DoRelation()` 读上限，把 `- x` 读进上限，求和缺操作数；`\lim` 与带 `\limits` 的同样。
4. 产品错误：`latex.rs:676–685`，`refs/formula.rs:59–92`。只写 `\!` 译成空串，确定按钮可用，提交后对话框关闭而公式没有插入。
5. 产品错误：`refs/formula.rs:76–87`。先去掉首尾空格再解析，`  a}` 的错误报在第 2 个字符，实为第 4 个。
6. 说明错误：`docs/help.md:123`。`\middle` 只收 `|`，帮助没有写。
7. 证据不符：`latex/tests/kernel.rs:47–87`，`tasks/TASKS.md:4343`。完成标准要经 `formula.insert` 插入后读回，两条全表测试走的是 `text.formula`。

核对通过：两个依赖钉在 `=0.1.14`；默认 StarMath，切换写法不改文字；表外命令在解析前按原文报出；八种语言的键与变量齐全；更新日志 #271 中英文无误。
