# R30.61 第 1 轮（编号 bq）：FAIL

审查者：Lody reviewer，2026-12-26T12:00Z，提交 3ae9e3f8（父提交 a7bde6b2），只读，未编译、未跑测试。bp 第 3 轮的四个反例均已消除。另有两处：

1. 产品错误：`preview/timeline.rs:300–312`、`preview/filters.rs:16–20、54–59`、`docs/compatibility.md:120`。同一对象先设 `vertical-out` 的对开进入，再设方向为 `9` 的轮子：`only_fades()` 以 `filters::opens()` 判断另一条是否属于四种滤镜，它还要求方向画得出，故轮子不算；轮子退成淡入，对开仍照画，与“两者均退成淡入”不符。
2. 说明错误：`preview/timeline.rs:280–284、374–386`、`docs/decisions.md:1931`、`docs/compatibility.md:120`。先开始逐字动作路径，0.25 秒后开始逐字放大缩小：路径的 `cells` 已清空，不参与错峰的次序，后开始的仍逐字播；决定写“次序不变”，兼容说明写其余几种全程整块播。可只改说明。

放映从整页排期继承 `fades`，核对无误。已声明的近似、收窄与未完成的平台验证，不计入打回。
