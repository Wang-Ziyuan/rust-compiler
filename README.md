# 基于 Cargo 的 SysY 编译器项目

根据 [北大编译实践在线文档](https://pku-minic.github.io/online-doc/#/) 完成的
小型编译器项目，完成了lv1 - lv9的部分。 

主要目的是辅助熟悉Rust项目的搭建，以及复习一些基础的编译原理。
项目局限于通过测试的水平，没有写额外的编译优化。不过像文档里“将所有变量都分配到栈上”
这种操作个人感觉过于离谱，按照自己的理解对编译过程做了一些调整。后续有时间的话可能会继续完善一些细节，或者增加一些编译优化的功能。

纯古法编程，也许是最后一个手写的代码项目。

## 运行方法
假设待编译的SysY源文件为 `hello.c`, 你可以使用如下命令进行编译:

得到koopa IR的中间层表示程序
```sh
cargo run -- -koopa hello.c -o hello.koopa
```

得到RISC-V汇编代码 
```sh
cargo run -- -riscv hello.c -o hello.asm
```