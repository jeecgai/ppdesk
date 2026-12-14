# PP远程（ppdesk-rs）无法直连原因分析报告

## 一、问题现象

- **控制端（本机）**：macOS 27.2.1，物理网卡 `en0` IP `192.168.1.94`；系统存在代理软件 TUN 虚拟网卡 `utun4`（`198.18.0.1`），代理出口 IP `48.47.5.237`。
- **被控端**：`MS-LGSYUZNJLEXR`（设备号 `586 700 889`，Windows，未开代理），内网网段 `192.168.1.x`，公网地址 `115.171.169.172`（北京联通）。
- **网络拓扑**：双方**不在同一个局域网**，仅因两侧路由器均使用了 `192.168.1.0/24` 网段。
- **界面表现**：工具栏显示 `中转 UDP ⚠ 509 ms`，并提示：
  > 双方地址在同一网段，但直连失败，已改走中转（延迟更高）。可能两台电脑不在同一个网络（如连了不同的 Wi-Fi）……

---

## 二、日志与代码排查结果

### 1. ICE 协商结果（`~/Library/Application Support/dev.prompt2app.ppdesk.rs/logs/ppdesk.old.log` 第 17540 行）

在 `2026-12-11T14:34:25.767Z` 会话 `b7f3db06-a547-47e6-a262-4e3af9977260` 的 ICE 汇总日志中：

```text
[ICE] 已连接 +4661ms 选中 中转 UDP：本地 relay/udp(public 124.156.182.*) ⇄ 对方 srflx/udp(public 115.171.169.*) RTT 454ms；
本地候选 host/udp:lan srflx/udp:public relay/udp:public；
对方候选 host/udp:lan×2 srflx/udp:public relay/udp:public；
候选对 succeeded×1；同一网段；⚠ 局域网直连失败
```

关键信息：
- 当日 `14:22` ~ `14:34` 共 7 次连接全部只有 **`候选对 succeeded×1`**，即仅有 `本地 relay ⇄ 对方 srflx` 一条中转通路成功，`host ⇄ host` 与 `srflx ⇄ srflx` 全部失败。
- 由于两侧内网均为 `192.168.1.x`，[rtc-common.js](../desktop/ui/common/rtc-common.js#L537-L564) 判定 `sameSubnet = true`，从而触发“双方地址在同一网段，但直连失败”的提示。

### 2. 历史修复（`110aa51`）是否生效？

检查提交 `110aa51`（*开着代理软件时也能跨网络直连*）引入的两项机制：
1. **假 IP 替换（`fakeip.rs`）**：在 `ppdesk.log` 中已明确看到：
   > `desk.prompt2app.dev 被代理软件解析成假 IP（198.18.0.14），STUN / TURN 改用真实地址 34.150.105.173`
   说明假 IP 替换已生效。
2. **UDP 绑定物理网卡（[ifbind.rs](../desktop/crates/ppdesk-rtc/src/ifbind.rs)）**：[session.rs](../desktop/crates/ppdesk-viewer/src/session.rs#L276-L277) 与 [rtc_conn.rs](../desktop/crates/ppdesk-host/src/rtc_conn.rs#L255-L256) 均配置了 `ifbind::runtime()`，通过 `IP_BOUND_IF`（macOS）/ `IP_UNICAST_IF`（Windows）让各网卡 UDP socket 绕开 TUN。

---

## 三、本机 STUN 与 NAT 类型实测

为验证本机在开启代理 TUN 模式下 `IP_BOUND_IF` 是否真正绕开 TUN、以及本机是否为对称型 NAT，使用同一本地 UDP socket（绑定 `192.168.1.94` 并设置 `IP_BOUND_IF` 至 `en0`）分别向两个不同公网 STUN 目标发包：

| 目标地址 | 映射出的本机公网 IP:Port |
| :--- | :--- |
| `34.150.105.173:3478` | `111.197.232.50:10608` |
| `124.156.182.38:3478` | `111.197.232.50:10608` |

**实测结论**：
1. **本机未受代理 TUN 干扰**：拿到的出口 IP 是真实宽带出口 `111.197.232.50`（而非代理 IP `48.47.5.237`），`110aa51` 的绕过逻辑工作正常。
2. **本机不是对称型 NAT**：向两个不同公网 IP 发包映射出的端口完全一致（`10608`），本机属于 Cone NAT（通常为 Port Restricted Cone）。

---

## 四、根因结论

已排除的因素：
- ❌ 同一局域网未通（双方实际不在同一局域网）
- ❌ 本机代理软件 TUN 接管 STUN/打洞流量（实测 `IP_BOUND_IF` 已成功绕开）
- ❌ 本机为对称型 NAT（实测为 Cone NAT）
- ❌ 被控端开代理（已确认未开代理）

因此，本次跨网络 `srflx ⇄ srflx` 直连失败的原因聚焦在**被控端网络侧**：

1. **被控端处于对称型 NAT（Symmetric NAT）或双层 NAT（最可能）**
   - 常见于家庭宽带“光猫拨号 + 二级路由器”或运营商 CGNAT。
   - 当本机为 Port Restricted Cone NAT、被控端为 Symmetric NAT 时，被控端发往本机的打洞包源端口会不同于其向 STUN 服务器探测时的端口；本机路由器收到来自“未知端口”的 UDP 包会直接丢弃，导致双向打洞互相错过，只能回退到 TURN 中转。
2. **被控端防火墙或路由器策略拦截（次要可能）**
   - 虽然 ICE 双方同时发包通常会触发 Windows Defender 状态防火墙放行（且日志证明被控端能连通中转服务器 `124.156.182.*`），但如果第三方安全软件、严格入站规则或路由器/光猫 SPI 防火墙拦截了外部 UDP 入站，同样会导致打洞超时。
   - 另外，若被控端运行的是 `0205ae5` 之前的旧版本，Windows 上向不可达候选发包触发 `10052` 错误也会导致打洞套接字被关闭。

---

## 五、后续验证步骤

1. **10 秒排除防火墙**：在被控端（`MS-LGSYUZNJLEXR`）临时关闭 Windows 防火墙（或确认已放行专用和公用网络），重连一次：
   - 若直接直连成功 → 确认为防火墙拦截；
   - 若仍走中转 → 确认为被控端网络拓扑（对称型 NAT / 双层 NAT / 运营商限制）问题。
2. **排查被控端 NAT 类型与版本**：
   - 确认被控端已更新至包含 `0205ae5` 修复的版本；
   - 若确认被控端为对称型 NAT，可尝试将光猫改为桥接由主路由器拨号（消除双层 NAT），或在路由器中开启 UPnP / 将被控端设为 DMZ。
