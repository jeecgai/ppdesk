/* 英文词典：公共部分（rtc-common.js、悬浮条 overlay、几个页面都用到的按钮文字）。key 是界面里的中文原文（见 common/i18n.js），值可为 { one, other } 表示单复数。 */
(function (L) {
  L.en = Object.assign(L.en || {}, {
    // ---- rtc-common.js：画质 / 清晰度 / 指针模式 / 平台名
    '流畅': 'Smooth',
    '均衡': 'Balanced',
    '高清': 'HD',
    '自动': 'Auto',
    '原画': 'Original',
    '只显示对方的指针': 'Show Only Peer Pointer',
    '显示本机指针': 'Show Local Pointer',
    '未知系统': 'Unknown OS',
    'PP远程': 'PPDesk',

    // ---- rtc-common.js：错误信息（会显示给用户）
    '通道已关闭': 'Channel closed',
    '文件通道未就绪': 'File channel not ready',
    '已取消': 'Cancelled',
    '连接已断开': 'Connection lost',

    // ---- rtc-common.js：连接方式（直连 / 中转）与 ICE 排障日志
    '中转': 'Relay',
    '直连': 'Direct',
    '中转 {proto}': 'Relay {proto}',
    '中转（对方）': 'Relay (peer)',
    '无': 'None',
    '无 ICE 统计': 'No ICE stats',
    '选中 {path}：本地 {local} ⇄ 对方 {remote}': 'Selected {path}: local {local} ⇄ peer {remote}',
    '尚无选中的候选对': 'No candidate pair selected yet',
    '本地候选 {list}': 'Local candidates {list}',
    '对方候选 {list}': 'Peer candidates {list}',
    '候选对 {list}': 'Candidate pairs {list}',
    '同一网段': 'same subnet',
    '同一公网出口': 'same public address',
    '本机有代理 TUN 网卡': 'local proxy TUN adapter',
    '局域网直连失败': 'LAN direct connection failed',

    // ---- rtc-common.js：「局域网直连失败」的原因说明
    '双方地址在同一网段（像在同一局域网），但直连失败，已改走中转服务器（延迟更高、画质受限）。可能原因：':
      'Both computers have addresses in the same subnet (as if on the same LAN), but the direct connection failed, so traffic goes through the relay server (higher latency, limited quality). Possible causes:',
    '两台电脑其实不在同一个网络（例如连的是不同的 Wi-Fi，或路由器隔离了 Wi-Fi 和有线），只是地址段相同':
      'The two computers are not actually on the same network (for example, different Wi-Fi networks, or the router isolates Wi-Fi from wired). They only share an address range',
    '本机的 PP远程 没有「本地网络」权限（系统设置 › 隐私与安全性 › 本地网络，打开 PP远程 后重新连接）':
      'PPDesk does not have Local Network permission on this computer (System Settings › Privacy & Security › Local Network; turn it on for PPDesk, then reconnect)',
    '本机开着代理软件的 TUN/增强模式（如 Clash），局域网流量被它接管':
      'A proxy app in TUN/enhanced mode on this computer (such as Clash) is intercepting LAN traffic',
    '代理软件（如 Clash 的 TUN/增强模式）接管了局域网流量':
      'A proxy app in TUN/enhanced mode (such as Clash) is intercepting LAN traffic',
    '对方电脑的防火墙拦截了 PP远程': 'A firewall on the remote computer is blocking PPDesk',
    '局域网直连失败，已改走中转': 'LAN direct connection failed, switched to relay',
    '双方地址在同一网段，但直连失败，已改走中转（延迟更高）。可能两台电脑不在同一个网络（如连了不同的 Wi-Fi）；':
      'Both computers are in the same subnet, but the direct connection failed and traffic switched to the relay (higher latency). The two computers may not be on the same network (for example, different Wi-Fi); ',
    '如果确实在同一网络，请在「系统设置 › 隐私与安全性 › 本地网络」里打开 PP远程，或关闭代理软件的 TUN 模式后重新连接':
      "if they are on the same network, turn on PPDesk in System Settings › Privacy & Security › Local Network, or turn off the proxy app's TUN mode, then reconnect",
    '如果确实在同一网络，可能是代理软件（TUN 模式）或防火墙拦截了局域网连接':
      'if they are on the same network, a proxy app (TUN mode) or a firewall may be blocking the LAN connection',
    '你和对方的地址在同一网段（像在同一局域网），但本次连接走了中转服务器（延迟更高、画质受限）。':
      "Your address and the peer's are in the same subnet (as if on the same LAN), but this connection goes through the relay server (higher latency, limited quality).",
    '如果两台电脑连的其实不是同一个网络（例如不同的 Wi-Fi），走中转是正常的，可以忽略这条提示。':
      'If the two computers are not on the same network (for example, different Wi-Fi), using the relay is normal and you can ignore this notice.',
    '如果确实在同一网络，最常见的原因是 macOS 没有给「{name}」本地网络权限（重装或更新后系统会重新询问，点过「不允许」就会一直走中转）。':
      'If they are on the same network, the most common cause is that macOS has not given {name} Local Network permission. After a reinstall or update macOS asks again, and if "Don\'t Allow" was clicked, the connection keeps using the relay.',
    '请在「系统设置 › 隐私与安全性 › 本地网络」里打开「{name}」，然后断开重新连接。':
      'Turn on {name} in System Settings › Privacy & Security › Local Network, then disconnect and reconnect.',
    '如果已经打开，可能是代理软件的 TUN / 增强模式（如 Clash）接管了局域网流量。':
      'If it is already on, a proxy app in TUN / enhanced mode (such as Clash) may be intercepting LAN traffic.',

    // ---- rtc-common.js：视频统计日志（formatVideoLog，一行一行的排障信息）
    '无视频统计': 'No video stats',
    '采集 --fps{cap}（期间重新抓屏）': 'Capture --fps{cap} (screen re-captured in this interval)',
    '采集 {fps}fps{cap}': 'Capture {fps}fps{cap}',
    '编码 {fps}fps': 'Encode {fps}fps',
    '发送 {bps}': 'Send {bps}',
    '目标 {bps}': 'Target {bps}',
    '可用带宽 {bps}': 'Available {bps}',
    '受限 {reason}（{busy}）': 'Limited {reason} ({busy})',
    '受限 {reason}': 'Limited {reason}',
    '关键帧 +{kf} PLI +{pli}': 'Keyframes +{kf} PLI +{pli}',
    '关键帧 +{kf} PLI +{pli} NACK +{nack}': 'Keyframes +{kf} PLI +{pli} NACK +{nack}',
    '接收 {fps}fps': 'Receive {fps}fps',
    '解码 {fps}fps': 'Decode {fps}fps',
    '码率 {bps}': 'Bitrate {bps}',
    '丢弃 {n} 帧': { one: 'Dropped 1 frame', other: 'Dropped {n} frames' },
    '卡顿 {n} 次 {sec}s': { one: 'Stalled once {sec}s', other: 'Stalled {n} times {sec}s' },
    '丢包 {n}': 'Packet loss {n}',
    '抖动 {ms}ms': 'Jitter {ms}ms',
    '光标 {rate}次/s': 'Cursor {rate}/s',
    '，': ', ',
    '；': '; ',

    // ---- overlay：被控端悬浮条（overlay.html 静态文字由 i18n.js 自动翻译，这里是页面脚本里动态生成的）
    '正在被远程控制 · 点一下查看详情或断开，按住可拖动': 'Being remotely controlled · Click to view details or disconnect, press and hold to drag',
    '上一个会话': 'Previous Session',
    '下一个会话': 'Next Session',
    '隐藏提示条': 'Hide Bar',
    '断开': 'Disconnect',
    '全部断开': 'Disconnect All',
    '{n} 个会话': { one: '{n} session', other: '{n} sessions' },
    '设备 {id}（{name}）正在远程控制本机': 'Device {id} ({name}) is remotely controlling this computer',
    '设备 {id} 正在远程控制本机': 'Device {id} is remotely controlling this computer',
    '{id}（{name}）正在远程控制本机': '{id} ({name}) is remotely controlling this computer',
    '{id} 正在远程控制本机': '{id} is remotely controlling this computer',
    '未知': 'Unknown',
    '该设备': 'this device',
    '断开 {id} 的远程控制': 'Disconnect remote control for {id}',
    '菜单栏': 'menu bar',
    '任务栏右下角托盘': 'system tray',
    '隐藏提示条（也可右键提示条）：本次远控期间不再显示，{tray}的 PP远程 图标会显示「远控中」，可在它的菜单里重新显示或断开':
      'Hide the bar (or right-click it). It stays hidden during this remote session. The PPDesk icon in the {tray} shows "Remote Control Active", where you can show the bar again or disconnect.'
  });
})(window.__PPDESK_LOCALES__ = window.__PPDESK_LOCALES__ || {});
