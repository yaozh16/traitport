# 业务迁移与性能覆盖交叉表

**先判断每个业务场景能否完整迁移，再判断主要路径有没有代表性性能数据。** 点击编号可查看[覆盖目录](coverage-layout.md)中的调用方、实现、功能证据和测例源码。

| 目标 | 分母 | 已有证据 | 通过条件 |
| --- | --- | --- | --- |
| 场景支持 | 63 个去重业务需求 | 2 项直接、34 项有等价改造方案，其中 7 项有完整功能证据 | 逐项验证原语义和改造后行为，组合场景须在同一宿主联通 |
| 高频候选操作 | 20 项，归为 11 组候选 | 0 组完整计量 | 关键成本进入计时，输入和执行分布有业务依据 |
| 启动装配 | 2 组关键场景 | 0 组完整计量 | 验证同一宿主按选择装配及首次业务结果 |

[24 个业务操作](../../benchmark/cases/business_operations/README.md)关联 23 项需求，含全部 20 项高频候选。每个操作都有 10 种独立实现。[2026 年 12 月 16 日的测量](../../benchmark/cases/business_operations/README.md#measurements)记录了 TraitPort 的 23 个操作。余下的跨等待点借用当时只测了静态直接调用和 dyn-loader。末表单列业务操作链接，局、偏及原因仅针对原有通用测例。

性能优先级依据循环、批次、回调或请求入口的静态证据。候选组是初筛，尚无生产频次和成本占比。其余操作仍需功能验证。通用微测例不计入业务支持分母。

## 项目 × 迁移结果

| 项目 | 需求 | A 直接 | B 等价改造 | C 有损 | D 无解 | 待确认 | 已有完整功能证据 | 高频候选项 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| AcTrail | 39 | 2 | 20 | 2 | 1 | 14 | 4 | 8 |
| xiaoO | 12 | 0 | 4 | 0 | 0 | 8 | 0 | 5 |
| RAM-A | 13 | 0 | 10 | 0 | 0 | 3 | 3 | 8 |
| 去重合计 | 63 | 2 | 34 | 2 | 1 | 24 | 7 | 20 |

xiaoO 和 RAM-A 都有[共享处理器跨等待点借用上下文](coverage-layout.md#req-04.03.01)，合计只计一次。统计范围限三个项目已抽取的需求。未在样本中发现的能力仍需随新项目补充。

**装配验收**以同一个宿主可执行文件为准。替换配置和库组合后，分别校验选中实现、未选模块无实例、首个业务结果与静态程序一致，并验证部分启动失败后的清理。单项 A 或 B 无法替代这项联调。

## 业务需求 × TraitPort 能力

单元格列出可以复用或最接近的机制，空白表示未选用。**结论按整行判定**。A 直接表达，B 等价改造，C 有损，D 在当前约束下无解，待确认表示尚有关键约束缺证据。功能列的 ✓ 表示已有覆盖该项的可运行证据。

能力依据包括[加载与库寿命](../../crates/traitport/src/loader.rs)、[工厂、方法和切片](../../crates/traitport-macros/src/lib.rs#L23)、[值编码与借用](../../crates/traitport/src/value/mod.rs#L54)、[作用域回调](../../crates/traitport/src/callback.rs#L18)和[文本访问](../../crates/traitport/src/visitor.rs#L5)。

| 业务需求 | 加载 | 对象 | 借用 | 值传递 | 回调 | 结论 | 功能 | 适配方式、损失或待证条件 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [01.01.01](coverage-layout.md#req-01.01.01) AcTrail · 同接口多库工厂选择 | 多库 | 工厂 |  |  |  | A | ✓ | 按来源分别创建 |
| [01.01.02](coverage-layout.md#req-01.01.02) AcTrail · 按组校验并创建 | 多库 | 工厂 |  | 配置、错误 |  | B | — | 宿主先校验再显式初始化 |
| [01.01.03](coverage-layout.md#req-01.01.03) AcTrail · 部分成功补偿 | 多库 | 实例 |  | 编号、错误 |  | B | — | 跟踪成功项并按序补偿 |
| [01.01.04](coverage-layout.md#req-01.01.04) AcTrail · 工作线程交接 | 库寿命 | 实例 |  |  |  | 待确认 | — | 代理能否在线程间交接 |
| [01.02.01](coverage-layout.md#req-01.02.01) AcTrail · 可选服务注入 | 选库 | 工厂 |  |  | 作用域 | 待确认 | — | 共享写入端口能否回传 |
| [01.02.02](coverage-layout.md#req-01.02.02) AcTrail · 启动失败策略 | 绑定 | 工厂 |  | 错误 |  | B | — | 宿主区分继续和终止 |
| [01.02.03](coverage-layout.md#req-01.02.03) AcTrail · 多路服务授权 | 库寿命 | 实例 |  |  | 作用域 | 待确认 | — | 授权与共享服务能否跨调用存活 |
| [01.02.04](coverage-layout.md#req-01.02.04) AcTrail · Wasm 隔离 | 可信库 |  |  |  |  | D | — | 需保留独立隔离执行器 |
| [01.03.01](coverage-layout.md#req-01.03.01) AcTrail · 注销并排空 | 库寿命 | 析构 |  |  |  | 待确认 | — | 在途任务和通道能否先排空 |
| [01.03.02](coverage-layout.md#req-01.03.02) AcTrail · 有序关停 | 库寿命 | 实例 |  | 错误 |  | B | — | 保留首错仍继续关闭 |
| [01.03.03](coverage-layout.md#req-01.03.03) AcTrail · 断开失败重试 |  | 实例 |  | 错误 |  | B | — | 保留失败实例及残余资源 |
| [01.04.01](coverage-layout.md#req-01.04.01) xiaoO · 发现并注册工具 | 绑定 | 工厂 |  | 规格 |  | 待确认 | — | 异步发现和持有共享执行器 |
| [01.04.02](coverage-layout.md#req-01.04.02) xiaoO · 工具规格一致性 | 绑定 |  |  | 标识 |  | B | — | 宿主校验重名和配对 |
| [01.04.03](coverage-layout.md#req-01.04.03) RAM-A · 按名校验事件 |  | 实例 |  | 字段定义 |  | B | ✓ | 调用前拒绝无效载荷 |
| [01.04.04](coverage-layout.md#req-01.04.04) RAM-A · 重启恢复会话 |  | 实例 |  | 可选记录 |  | B | — | 宿主筛选休眠项并重建引用 |
| [02.01.01](coverage-layout.md#req-02.01.01) AcTrail · 保留策略查询 |  | 标量 |  |  |  | A | — | 无参布尔返回 |
| [02.01.02](coverage-layout.md#req-02.01.02) AcTrail · 排空循环短路 |  | 标量 |  |  |  | B | ✓ | 拆为两次按需查询 |
| [02.01.03](coverage-layout.md#req-02.01.03) AcTrail · 有序映射输入 |  |  | 记录 | 键值序列 |  | B | — | 保留顺序和唯一性，计转换 |
| [02.01.04](coverage-layout.md#req-02.01.04) AcTrail · 批量路径输入 |  |  | 记录切片 | 错误 |  | B | — | 定义嵌套元素的值契约 |
| [02.01.05](coverage-layout.md#req-02.01.05) AcTrail · 事件逐条移交 |  |  |  | 事件、错误 |  | B | ✓ | 按值消费，保留错误方向 |
| [02.01.06](coverage-layout.md#req-02.01.06) AcTrail · 修改运行时并接收 FD |  | 实例 | 可写切片 | 命令 |  | 待确认 | — | 任意对象修改与唯一关闭无证明 |
| [02.02.01](coverage-layout.md#req-02.02.01) AcTrail · 查询三态 |  |  |  | 可选值、错误 |  | B | — | 区分缺失和失败 |
| [02.02.02](coverage-layout.md#req-02.02.02) AcTrail · 异构快照 |  |  |  | 嵌套集合 |  | B | — | 逐层转换，租约另计 |
| [02.02.03](coverage-layout.md#req-02.02.03) AcTrail · 返回引用集合 |  |  | 输入 | 索引 |  | 待确认 | — | 须先证明引用来源 |
| [02.02.04](coverage-layout.md#req-02.02.04) AcTrail · 嵌套事件及静态标识 |  |  | 文本 | 副本 |  | C | — | 复制丢失引用身份与静态保证 |
| [02.03.01](coverage-layout.md#req-02.03.01) RAM-A · 批量向量配对 |  |  | 文本切片 | 浮点矩阵 |  | B | — | 校验数量和原序，等待另计 |
| [02.03.02](coverage-layout.md#req-02.03.02) RAM-A · 跨库再借用 | 库寿命 |  | 字节 | 拥有值 |  | 待确认 | — | 原库延迟释放与跨线程共享 |
| [03.01.01](coverage-layout.md#req-03.01.01) AcTrail · 多接口共享状态 |  | 实例 |  |  |  | B | — | 同线程代理扁平转发 |
| [03.01.02](coverage-layout.md#req-03.01.02) AcTrail · 派生 ID 分配器 |  | 工厂、实例 |  |  |  | 待确认 | — | 子对象独立持有且共用连接 |
| [03.01.03](coverage-layout.md#req-03.01.03) AcTrail · 流解析器跨线程 |  | 实例 |  | 事件 |  | 待确认 | — | 独立解析状态与 Send |
| [03.02.01](coverage-layout.md#req-03.02.01) AcTrail · 事务消费终结 |  | 实例 |  | 凭证、错误 |  | 待确认 | — | 同源写入、仅终结一次及失败回滚 |
| [03.02.02](coverage-layout.md#req-03.02.02) AcTrail · 泛型错误回调 |  |  |  | 错误 |  | B | — | FnOnce 留在宿主 |
| [03.02.03](coverage-layout.md#req-03.02.03) AcTrail · 租约借读及释放 |  | 实例 | 凭证 | 快照、错误 |  | B | — | 消费释放且保留双错 |
| [03.03.01](coverage-layout.md#req-03.03.01) xiaoO · 借用可选子接口 |  | 实例 | 共享借用 |  |  | 待确认 | — | 父对象寿命与包装器转发 |
| [03.03.02](coverage-layout.md#req-03.03.02) RAM-A · 具体后端特化 |  | 标量 |  | 结果、错误 |  | B | — | 用显式能力协商替代下转 |
| [03.03.03](coverage-layout.md#req-03.03.03) xiaoO · 按调用者过滤 |  | 工厂 | 规格 |  |  | 待确认 | — | 短借用结束后能否继续执行 |
| [03.03.04](coverage-layout.md#req-03.03.04) RAM-A · 组件身份缓存 |  | 实例 |  | 标识、结果 |  | B | — | 宿主保留键和跳过逻辑 |
| [04.01.01](coverage-layout.md#req-04.01.01) AcTrail · 逐条访问样本 |  |  | 字节 |  | 文本 | B | — | 样本编码及末帧传递计数或错误 |
| [04.01.02](coverage-layout.md#req-04.01.02) AcTrail · 后台刷新轮询 | 库寿命 | 实例 |  |  | 作用域 | 待确认 | — | 闭包跨线程存活与唯一取回 |
| [04.02.01](coverage-layout.md#req-04.02.01) AcTrail · 完成后唤醒 |  |  |  | 完成记录 |  | B | — | 队列和通知留在宿主 |
| [04.02.02](coverage-layout.md#req-04.02.02) AcTrail · 共享批次分发 |  |  | 切片 | 副本 |  | C | — | 逐路复制失去共享与惰性 |
| [04.02.03](coverage-layout.md#req-04.02.03) AcTrail · 非阻塞逐路投递 |  |  |  | 状态序列 |  | B | ✓ | 保留满队列和关闭的区别 |
| [04.02.04](coverage-layout.md#req-04.02.04) AcTrail · 出队复查实例 | 库寿命 | 实例 |  |  |  | 待确认 | — | 任务时限与实例失效竞态 |
| [04.03.01](coverage-layout.md#req-04.03.01) xiaoO、RAM-A · 异步借用上下文 |  | 实例 | 共享借用 | 结果 |  | 待确认 | — | 等待期间借用与释放 |
| [04.03.02](coverage-layout.md#req-04.03.02) xiaoO · 按副作用调度 |  | 批调用 |  | 结果 |  | 待确认 | — | 并发汇合、原序与取消 |
| [04.03.03](coverage-layout.md#req-04.03.03) RAM-A · 专属线程应答 |  | 实例 |  | 请求、结果 |  | B | ✓ | 插件持有线程，显式关闭并等待 |
| [04.03.04](coverage-layout.md#req-04.03.04) RAM-A · 分批向量进度 |  |  | 文本切片 | 向量 | 标量 | 待确认 | — | 异步等待与失败后进度 |
| [05.01.01](coverage-layout.md#req-05.01.01) AcTrail · 等待与就绪转换 |  | 实例 |  | 凭证、错误 |  | B | — | 保留操作状态，消费旧凭证 |
| [05.01.02](coverage-layout.md#req-05.01.02) AcTrail · 放弃等待 | 库寿命 | 析构 |  |  |  | 待确认 | — | 撤销与描述符寿命 |
| [05.01.03](coverage-layout.md#req-05.01.03) AcTrail · 固定探针文件 | 库寿命 | 实例 | 计划 |  |  | 待确认 | — | 绑定完成前外部资源仍有效 |
| [05.01.04](coverage-layout.md#req-05.01.04) AcTrail · 就绪描述符轮询 |  | 标量 |  | 描述符列表 |  | 待确认 | — | 注册、撤销和关闭责任 |
| [05.02.01](coverage-layout.md#req-05.02.01) AcTrail · 按跟踪交还尾批 |  | 实例 |  | 批次、错误 |  | B | — | 队列留在插件，失败可重试 |
| [05.02.02](coverage-layout.md#req-05.02.02) AcTrail · 延期票据结算 |  | 实例 |  | 进度 |  | B | — | 宿主保留期限和旧票 |
| [05.03.01](coverage-layout.md#req-05.03.01) xiaoO · 增量流重置 |  |  |  | 增量、结果 | 作用域 | 待确认 | — | 跨等待点回调及重试顺序 |
| [05.03.02](coverage-layout.md#req-05.03.02) xiaoO · 首块与空闲超时 |  |  |  | 状态、错误 |  | B | — | 由提供者按传输进度计时 |
| [05.03.03](coverage-layout.md#req-05.03.03) xiaoO · 延后打开读取器 |  | 实例 | 元数据 | 错误 |  | 待确认 | — | 独立异步流的寿命和取消 |
| [05.03.04](coverage-layout.md#req-05.03.04) RAM-A · 扫描逐行中止 |  |  | 二进制行 |  | ByteVisitor | B | ✓ | 就绪与逐行继续标志，生产者检查返回值 |
| [05.03.05](coverage-layout.md#req-05.03.05) xiaoO · 取消传播 |  | 实例 |  | 取消状态 |  | 待确认 | — | 传输、事件与会话记录一致性 |
| [05.04.01](coverage-layout.md#req-05.04.01) xiaoO · 工具钩子短路 |  |  |  | 阶段结果 |  | B | — | 宿主按序拒绝、改写或恢复 |
| [05.04.02](coverage-layout.md#req-05.04.02) RAM-A · 重排失败降级 |  |  |  | 候选、错误 |  | B | — | 保留原序副本及裁剪策略 |
| [05.04.03](coverage-layout.md#req-05.04.03) RAM-A · 预取驱逐降级 |  |  |  | 响应状态 |  | B | — | 分离计划量与完成量 |
| [05.04.04](coverage-layout.md#req-05.04.04) RAM-A · 批写原子性 |  | 实例 | 记录切片 | 错误 |  | B | — | 整批委托，事务留在后端 |
| [05.04.05](coverage-layout.md#req-05.04.05) xiaoO · 挂起保留令牌 |  |  |  | 结果变体 |  | B | — | 宿主延迟记录并保留调用身份 |

## 关键操作 × 性能测量

下表列出整组验收条件。每组按编号回查源码。不同项目复用同类参数时仍应分别验证其契约。测量时以同业务的静态实现为基线，优先比较 CPU，再比较内存。阻塞与异步路径另报墙钟延迟。

| 类别 | 操作 | 需求 | 调用单位 | 计时与校验条件 | 关键指标 |
| --- | --- | --- | --- | --- | --- |
| 装配 | 选择两组实现 | [01.01.01](coverage-layout.md#req-01.01.01)、[01.01.02](coverage-layout.md#req-01.01.02)、[01.01.03](coverage-layout.md#req-01.01.03) | 每次冷启动 | 同一宿主切换两份清单，未选项零创建，含失败补偿 | 启动至首个正确结果，峰值 RSS |
| 装配 | 动态发现工具 | [01.04.01](coverage-layout.md#req-01.04.01)、[01.04.02](coverage-layout.md#req-01.04.02) | 每次发现 | 多来源、重复项、注册表发布，固定发现响应 | 发现至发布耗时、峰值 RSS |
| 热 | 采集循环 | [02.01.02](coverage-layout.md#req-02.01.02)、[05.01.04](coverage-layout.md#req-05.01.04) | 每轮排空 | 空闲、活跃、仅积压三条路径，保留短路和就绪检查 | 每轮 CPU，空闲唤醒次数 |
| 热 | 策略与事件写入 | [02.01.03](coverage-layout.md#req-02.01.03)、[02.01.05](coverage-layout.md#req-02.01.05) | 逐事件 | 变长字段、映射构造、按值移交、写入错误，分开计两段 | 每事件 CPU，分配量 |
| 热 | 记录批写 | [02.01.04](coverage-layout.md#req-02.01.04)、[05.04.04](coverage-layout.md#req-05.04.04) | 每批及每条 | 分别测嵌套记录借用和事务批写，改变批长，保留失败回滚 | 每批与每条 CPU，峰值 RSS |
| 热 | 扫描与回调 | [04.01.01](coverage-layout.md#req-04.01.01)、[05.03.04](coverage-layout.md#req-05.03.04) | 每行回调 | 分两套契约测完整扫描与可停止扫描，含解码及早停 | 每个已交付样本 CPU，停止延迟 |
| 热 | 多路投递 | [04.02.02](coverage-layout.md#req-04.02.02)、[04.02.03](coverage-layout.md#req-04.02.03) | 每批每路 | 多消费者共享同一批，分别返回成功、满和关闭 | 每次投递 CPU，峰值 RSS |
| 热 | 异步分派 | [01.04.03](coverage-layout.md#req-01.04.03)、[04.03.01](coverage-layout.md#req-04.03.01) | 每次工具或事件请求 | 分项目重放，同步完成与真实挂起，保留借用，事件路径另测校验拒绝 | 每请求 CPU，完成延迟 |
| 热 | 工具执行 | [04.03.02](coverage-layout.md#req-04.03.02)、[05.04.01](coverage-layout.md#req-05.04.01) | 每批及每工具 | 串行与并发汇合，钩子继续、短路、恢复，校验结果原序 | 每工具 CPU，整批延迟 |
| 热 | 流式交付 | [05.03.01](coverage-layout.md#req-05.03.01)、[05.03.02](coverage-layout.md#req-05.03.02) | 每传输块及每增量 | 区分传输块与解析增量，含心跳、重试重置和首块超时 | 每块 CPU，首块及尾延迟 |
| 热 | 向量批次 | [02.03.01](coverage-layout.md#req-02.03.01)、[04.03.04](coverage-layout.md#req-04.03.04) | 每文本及每批 | 改变维度和批长，保序、校验返回数量，完成才通知进度 | 每向量 CPU，峰值 RSS |
| 热 | 同步转异步 | [04.03.03](coverage-layout.md#req-04.03.03) | 每次 SDK 调用 | 专属线程收发和独立应答，分开测空队列与排队 | 每请求 CPU，往返延迟 |
| 热 | 缓存调度 | [05.04.03](coverage-layout.md#req-05.04.03) | 每轮有候选时 | 不同长度哈希批次，区分成功、无应答与降级 | 每批 CPU，每项 CPU |

线上确认时按项目分别采集调用次数、累计 CPU、峰值驻留内存、输入规模和并发分布。优先选择调用密集或累计 CPU 高的路径，并保留低频但影响启动的装配场景。多项共用一条调用链时按同一批请求去重。

## 业务需求 × 现有 Benchmark

**局** 表示只能隔离其中一部分成本。**偏** 表示相近测例改变了关键语义。两者均不计入完整业务覆盖。空白表示未找到直接对应。列名链接到正式测例组，行号链接到具体变体和判断依据。

仅看原 10 组通用测例，20 项高频候选中，10 项至少有局部测例，8 项只有易误用的相近测例，2 项未找到对应测例。局部测例只支持测量共同操作，例如同步回调本身，不能据此估计异步等待或重试成本。

热为高频候选，装配单列，其他为暂未列入优先组的目标。数组等空列仍有基础能力价值。通用组的 22 个变体在目录 06–07 中单独核对。

| 业务需求 | 优先组 | [业务操作](../../benchmark/cases/business_operations/README.md) | [加载](../../benchmark/cases/library_loading/) | [单对象](../../benchmark/cases/single_object_calls/) | [多对象](../../benchmark/cases/random_object_calls/) | [多方法](../../benchmark/cases/interface_scaling/) | [生命周期](../../benchmark/cases/object_lifecycle/) | [调用链](../../benchmark/cases/plugin_chain_calls/) | [回调](../../benchmark/cases/host_callback_calls/) | [切片](../../benchmark/cases/slice_arguments/) | [数组](../../benchmark/cases/fixed_array_arguments/) | [复杂值](../../benchmark/cases/complex_value_calls/) | 通用测例不能外推的原因 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [01.01.01](coverage-layout.md#req-01.01.01) AcTrail · 同接口多库工厂选择 | 装配 | [assemble_single](../../benchmark/cases/business_operations/assemble_single/case.toml)、[assemble_pair](../../benchmark/cases/business_operations/assemble_pair/case.toml) | 局 |  | 局 |  |  |  |  |  |  |  | 单库绑定未计同接口多库发现，四实现将工厂创建放在计时前 |
| [01.01.02](coverage-layout.md#req-01.01.02) AcTrail · 按组校验并创建 | 装配 |  |  |  |  |  |  | 偏 |  |  |  |  | 四库链固定下游，缺配置校验和按需创建 |
| [01.01.03](coverage-layout.md#req-01.01.03) AcTrail · 部分成功补偿 | 装配 |  |  |  |  |  |  |  |  |  |  |  | 缺少多库部分成功后的补偿计量 |
| [01.01.04](coverage-layout.md#req-01.01.04) AcTrail · 工作线程交接 | 其他 |  |  |  | 偏 |  |  |  |  |  |  |  | 单线程对象集合没有工作线程交接 |
| [01.02.01](coverage-layout.md#req-01.02.01) AcTrail · 可选服务注入 | 其他 |  | 局 |  |  |  |  |  |  |  |  |  | 只测一次打开和绑定，未创建依赖图 |
| [01.02.02](coverage-layout.md#req-01.02.02) AcTrail · 启动失败策略 | 其他 |  | 局 |  |  |  |  |  |  |  |  |  | 无部分失败和恢复路径 |
| [01.02.03](coverage-layout.md#req-01.02.03) AcTrail · 多路服务授权 | 其他 |  |  |  |  |  |  |  | 偏 |  |  |  | 二选一回调没有服务授权或共享所有权 |
| [01.02.04](coverage-layout.md#req-01.02.04) AcTrail · Wasm 隔离 | 其他 |  |  |  |  |  |  |  |  |  |  |  | 缺少隔离与授权执行测例 |
| [01.03.01](coverage-layout.md#req-01.03.01) AcTrail · 注销并排空 | 其他 |  |  |  |  |  | 局 |  |  |  |  |  | 仅更换存活对象，未排空或注销服务 |
| [01.03.02](coverage-layout.md#req-01.03.02) AcTrail · 有序关停 | 其他 |  |  |  |  |  |  |  |  |  |  |  | 缺少多服务关闭失败路径 |
| [01.03.03](coverage-layout.md#req-01.03.03) AcTrail · 断开失败重试 | 其他 |  |  |  |  |  | 局 |  |  |  |  |  | 析构不返回可重试的关闭结果 |
| [01.04.01](coverage-layout.md#req-01.04.01) xiaoO · 发现并注册工具 | 装配 |  |  |  | 偏 |  |  |  |  |  |  |  | 固定四库没有远端发现和共享注册表 |
| [01.04.02](coverage-layout.md#req-01.04.02) xiaoO · 工具规格一致性 | 装配 | [tool_registry](../../benchmark/cases/business_operations/tool_registry/case.toml) | 偏 |  |  |  |  |  |  |  |  |  | 接口签名匹配没有检查业务标识冲突 |
| [01.04.03](coverage-layout.md#req-01.04.03) RAM-A · 按名校验事件 | 热 | [event_dispatch](../../benchmark/cases/business_operations/event_dispatch/case.toml) |  |  | 偏 |  |  |  |  |  |  |  | 随机索引默认目标有效，没有无效请求路径 |
| [01.04.04](coverage-layout.md#req-01.04.04) RAM-A · 重启恢复会话 | 其他 |  |  |  |  |  |  |  |  |  |  |  | 缺少跨进程重启的持久化与恢复测量 |
| [02.01.01](coverage-layout.md#req-02.01.01) AcTrail · 保留策略查询 | 其他 |  |  | 局 |  |  |  |  |  |  |  |  | 连续带参计算未覆盖无参能力查询与后续分支 |
| [02.01.02](coverage-layout.md#req-02.01.02) AcTrail · 排空循环短路 | 热 | [drain_gate](../../benchmark/cases/business_operations/drain_gate/case.toml) |  | 局 |  |  |  |  |  |  |  |  | 单一带参调用没有短路的第二次查询 |
| [02.01.03](coverage-layout.md#req-02.01.03) AcTrail · 有序映射输入 | 热 | [policy_map](../../benchmark/cases/business_operations/policy_map/case.toml) |  |  |  |  |  |  |  |  |  | 局 | 预制字符串向量未计逐次映射转换 |
| [02.01.04](coverage-layout.md#req-02.01.04) AcTrail · 批量路径输入 | 热 | [record_batch](../../benchmark/cases/business_operations/record_batch/case.toml) |  |  |  |  |  |  |  | 偏 |  | 局 | 标量前缀与单条嵌套记录均未覆盖记录切片 |
| [02.01.05](coverage-layout.md#req-02.01.05) AcTrail · 事件逐条移交 | 热 | [event_move](../../benchmark/cases/business_operations/event_move/case.toml) |  |  |  |  |  |  |  |  |  | 偏 | 结果方向相反，缺少消费输入及错误路径 |
| [02.01.06](coverage-layout.md#req-02.01.06) AcTrail · 修改运行时并接收 FD | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 两个只读参数缺少可变对象及资源移交 |
| [02.02.01](coverage-layout.md#req-02.02.01) AcTrail · 查询三态 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 只生成成功报告 |
| [02.02.02](coverage-layout.md#req-02.02.02) AcTrail · 异构快照 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 单一报告缺少异构事件集合和快照规模证据 |
| [02.02.03](coverage-layout.md#req-02.02.03) AcTrail · 返回引用集合 | 其他 |  |  |  |  |  |  |  |  |  |  | 偏 | 拥有结果无法证明引用身份 |
| [02.02.04](coverage-layout.md#req-02.02.04) AcTrail · 嵌套事件及静态标识 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 缺少多层借用和静态标识生命周期 |
| [02.03.01](coverage-layout.md#req-02.03.01) RAM-A · 批量向量配对 | 热 | [vector_batch](../../benchmark/cases/business_operations/vector_batch/case.toml) |  |  |  |  |  |  |  |  |  | 局 | 单份整数报告未计多向量维度、批次和错配 |
| [02.03.02](coverage-layout.md#req-02.03.02) RAM-A · 跨库再借用 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 同轮销毁缺少跨库再借用和延迟释放 |
| [03.01.01](coverage-layout.md#req-03.01.01) AcTrail · 多接口共享状态 | 其他 |  |  |  |  | 局 |  |  |  |  |  |  | 多方法同签名，未验证跨接口共享状态 |
| [03.01.02](coverage-layout.md#req-03.01.02) AcTrail · 派生 ID 分配器 | 其他 |  |  |  | 偏 |  |  |  |  |  |  |  | 集合实例没有父子资源共享 |
| [03.01.03](coverage-layout.md#req-03.01.03) AcTrail · 流解析器跨线程 | 其他 |  |  |  |  |  |  | 偏 |  |  |  |  | 递归对象未跨线程交接或结束流 |
| [03.02.01](coverage-layout.md#req-03.02.01) AcTrail · 事务消费终结 | 其他 | [transaction_finish](../../benchmark/cases/business_operations/transaction_finish/case.toml) |  |  |  |  | 局 |  |  |  |  |  | 创建和析构不保证同一事务中的多次写入 |
| [03.02.02](coverage-layout.md#req-03.02.02) AcTrail · 泛型错误回调 | 不适用 |  |  |  |  |  |  |  |  |  |  |  | 不适用 |
| [03.02.03](coverage-layout.md#req-03.02.03) AcTrail · 租约借读及释放 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 单次构造与释放没有中间借读和双错 |
| [03.03.01](coverage-layout.md#req-03.03.01) xiaoO · 借用可选子接口 | 其他 |  |  |  |  | 局 |  |  |  |  |  |  | 多方法均在同一对象上，没有返回借用子接口 |
| [03.03.02](coverage-layout.md#req-03.03.02) RAM-A · 具体后端特化 | 其他 |  |  |  |  |  |  |  |  |  |  |  | 缺少专用路径和回退路径的成本对照 |
| [03.03.03](coverage-layout.md#req-03.03.03) xiaoO · 按调用者过滤 | 其他 |  |  |  |  |  | 局 |  |  |  |  |  | 创建普通实例未经历授权和所有权分离 |
| [03.03.04](coverage-layout.md#req-03.03.04) RAM-A · 组件身份缓存 | 其他 |  |  |  |  |  |  | 偏 |  |  |  |  | 固定调用链每次执行各阶段 |
| [04.01.01](coverage-layout.md#req-04.01.01) AcTrail · 逐条访问样本 | 热 | [scan_all](../../benchmark/cases/business_operations/scan_all/case.toml) |  |  |  |  |  |  | 局 |  |  |  | 标量回调没有结构化逐条交付和借用累积 |
| [04.01.02](coverage-layout.md#req-04.01.02) AcTrail · 后台刷新轮询 | 其他 |  |  |  |  |  |  |  | 偏 |  |  |  | 同步作用域不能代表后台刷新 |
| [04.02.01](coverage-layout.md#req-04.02.01) AcTrail · 完成后唤醒 | 其他 |  |  |  |  |  |  |  | 偏 |  |  |  | 作用域内回调没有跨线程结果队列和唤醒 |
| [04.02.02](coverage-layout.md#req-04.02.02) AcTrail · 共享批次分发 | 热 | [route_batch](../../benchmark/cases/business_operations/route_batch/case.toml) |  |  |  |  |  |  | 偏 |  |  |  | 二选一没有共享批次的多路投递 |
| [04.02.03](coverage-layout.md#req-04.02.03) AcTrail · 非阻塞逐路投递 | 热 | [try_send](../../benchmark/cases/business_operations/try_send/case.toml) |  |  |  |  |  |  | 偏 |  |  |  | 没有背压或部分投递失败 |
| [04.02.04](coverage-layout.md#req-04.02.04) AcTrail · 出队复查实例 | 其他 |  |  |  |  |  | 局 |  |  |  |  |  | 替换对象时没有在途工作 |
| [04.03.01](coverage-layout.md#req-04.03.01) xiaoO、RAM-A · 异步借用上下文 | 热 | [async_borrow](../../benchmark/cases/business_operations/async_borrow/case.toml) |  |  |  |  |  |  |  |  |  | 局 | 两个借用只在同步调用栈内存活 |
| [04.03.02](coverage-layout.md#req-04.03.02) xiaoO · 按副作用调度 | 热 | [effect_plan](../../benchmark/cases/business_operations/effect_plan/case.toml) |  |  |  |  |  | 偏 |  |  |  |  | 递归串行调用没有并发汇合 |
| [04.03.03](coverage-layout.md#req-04.03.03) RAM-A · 专属线程应答 | 热 | [worker_reply](../../benchmark/cases/business_operations/worker_reply/case.toml) |  | 局 |  |  |  |  |  |  |  |  | 预绑定本地调用未计入排队、唤醒和退出 |
| [04.03.04](coverage-layout.md#req-04.03.04) RAM-A · 分批向量进度 | 热 | [batch_progress](../../benchmark/cases/business_operations/batch_progress/case.toml) |  |  |  |  |  |  | 局 |  |  |  | 同步标量回调没有等待和分批进度 |
| [05.01.01](coverage-layout.md#req-05.01.01) AcTrail · 等待与就绪转换 | 其他 |  |  |  |  |  |  |  |  |  |  |  | 缺少多轮非阻塞推进 |
| [05.01.02](coverage-layout.md#req-05.01.02) AcTrail · 放弃等待 | 其他 |  |  |  |  |  | 局 |  |  |  |  |  | 普通实例析构不包含撤销在途操作 |
| [05.01.03](coverage-layout.md#req-05.01.03) AcTrail · 固定探针文件 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 借用预制记录未涉及外部资源存活 |
| [05.01.04](coverage-layout.md#req-05.01.04) AcTrail · 就绪描述符轮询 | 热 | [poll_ready](../../benchmark/cases/business_operations/poll_ready/case.toml) |  |  |  |  |  |  |  |  |  |  | 缺少事件注册、超时与撤销 |
| [05.02.01](coverage-layout.md#req-05.02.01) AcTrail · 按跟踪交还尾批 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 每次生成新报告没有尾批保留与重试 |
| [05.02.02](coverage-layout.md#req-05.02.02) AcTrail · 延期票据结算 | 其他 |  |  |  |  |  |  |  |  |  |  |  | 缺少延期应答及替换后的旧票结算 |
| [05.03.01](coverage-layout.md#req-05.03.01) xiaoO · 增量流重置 | 热 | [stream_reset](../../benchmark/cases/business_operations/stream_reset/case.toml) |  |  |  |  |  |  | 局 |  |  |  | 作用域回调没有异步重试和清空事件 |
| [05.03.02](coverage-layout.md#req-05.03.02) xiaoO · 首块与空闲超时 | 热 | [stream_deadline](../../benchmark/cases/business_operations/stream_deadline/case.toml) |  |  |  |  |  |  |  |  |  |  | 缺少传输进度和解析事件错位的测量 |
| [05.03.03](coverage-layout.md#req-05.03.03) xiaoO · 延后打开读取器 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 一次返回完整报告没有延迟打开或分段读取 |
| [05.03.04](coverage-layout.md#req-05.03.04) RAM-A · 扫描逐行中止 | 热 | [scan_stop](../../benchmark/cases/business_operations/scan_stop/case.toml) |  |  |  |  |  |  | 局 |  |  |  | 单次标量回调未覆盖行载荷和中途停止 |
| [05.03.05](coverage-layout.md#req-05.03.05) xiaoO · 取消传播 | 其他 |  |  |  |  |  |  |  |  |  |  |  | 缺少请求在途取消和观察者一致性测例 |
| [05.04.01](coverage-layout.md#req-05.04.01) xiaoO · 工具钩子短路 | 热 | [hook_switch](../../benchmark/cases/business_operations/hook_switch/case.toml) |  |  |  |  |  | 偏 |  |  |  |  | 四层标量调用未覆盖短路与恢复 |
| [05.04.02](coverage-layout.md#req-05.04.02) RAM-A · 重排失败降级 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 成功返回报告未计候选副本和降级分支 |
| [05.04.03](coverage-layout.md#req-05.04.03) RAM-A · 预取驱逐降级 | 热 | [cache_ack](../../benchmark/cases/business_operations/cache_ack/case.toml) |  |  |  |  |  |  |  | 偏 |  |  | 标量切片没有路由、应答与降级状态 |
| [05.04.04](coverage-layout.md#req-05.04.04) RAM-A · 批写原子性 | 热 | [atomic_batch](../../benchmark/cases/business_operations/atomic_batch/case.toml) |  |  |  |  |  |  |  |  |  | 偏 | 单记录读取不覆盖批量写入的原子性 |
| [05.04.05](coverage-layout.md#req-05.04.05) xiaoO · 挂起保留令牌 | 其他 |  |  |  |  |  |  |  |  |  |  | 局 | 一次性结果没有挂起和延后记录 |
