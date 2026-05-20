# Learn_Rust_BS

用 Rust 学习 **SVPWM**（空间矢量脉宽调制）算法的练手项目。

> 教学优先于性能——代码注释用中文，清晰可读，不写炫技代码。

## 环境

- Rust edition 2024
- 运行：`cargo run`
- 测试：`cargo test`

## 学习路线

| 阶段 | 内容 | Commit |
|------|------|--------|
| 1 | 项目初始化，Hello World | `686c7b9` |
| 2 | 所有权：移动 / 克隆 / 借用 / 可变借用 / 引用规则 | `407b500` |
| 3 | String 类型、堆上内存分配、所有权移动、函数返回值 | `bfbba88` |
| 4 | Drop trait：作用域与自动释放 | `315f123` |
| 5 | 循环读取输入，`loop` / `break` 带返回值 | `bfbba88` |

## 代码结构

```
svpwm_learn/
├── Cargo.toml          # 项目配置 (edition 2024)
├── src/
│   └── main.rs         # 主入口 + 教学演示代码
└── README.md
```

### main.rs 中包含

- `TrackedString` —— 带 Drop 追踪的结构体，演示堆内存自动释放
- `scope_drop_demo()` —— 演示嵌套作用域与 Drop 调用时机
- `ring_input()` —— 循环读取输入，展示 `loop` 标签 + `break` 带返回值

## 许可证

MIT
