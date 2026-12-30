use crate::settings::Language;
impl Language {
    pub fn tr(self, text: &str) -> &str {
        if self == Self::Hans {
            return text;
        }
        let (tw, en) = match text {
            "配色文件" => ("配色檔案", "Skin folder"),
            "配色已刷新" => ("配色已重新整理", "Colors reloaded"),
            "无法打开配色文件夹" => ("無法開啟配色資料夾", "Cannot open the skin folder"),
            "无法读取配色文件" => ("無法讀取配色檔案", "Cannot read skin.ini"),
            "拖入多个视频可创建播放列表" => (
                "拖入多部影片可建立播放清單",
                "Drop multiple videos to create a playlist",
            ),
            "D3D11 零拷贝" => ("D3D11 零複製", "D3D11 zero-copy"),
            "实验性 · 重启后生效" => {
                ("實驗性 · 重啟後生效", "Experimental · Restart required")
            }
            "重启后生效，画面异常时请关闭零拷贝" => (
                "重啟後生效，畫面異常時請關閉零複製",
                "Restart to apply. Disable zero-copy if you see artifacts.",
            ),
            "自动下载更新" => ("自動下載更新", "Auto-download updates"),
            "安装新版  F5" => ("安裝新版  F5", "Install update  F5"),
            "检查更新  F5" => ("檢查更新  F5", "Check for updates  F5"),
            "正在检查或下载" => ("正在檢查或下載", "Checking / downloading"),
            "更新失败" => ("更新失敗", "Update failed"),
            "已是最新版" => ("已是最新版", "Up to date"),
            "新版已下载，按 F5 安装" => (
                "新版已下載，按 F5 安裝",
                "Update ready. Press F5 to install",
            ),
            "现在退出并安装更新吗？" => {
                ("現在退出並安裝更新嗎？", "Quit and install the update now?")
            }
            "播放列表" => ("播放清單", "Playlist"),
            "添加到列表" => ("新增到清單", "Add to playlist"),
            "添加" => ("新增", "Add"),
            "保存列表" => ("儲存清單", "Save list"),
            "列表已保存" => ("已儲存清單", "Playlist saved"),
            "请保存为 .m3u8" => ("請儲存為 .m3u8", "Use a .m3u8 filename"),
            "无法保存列表" => ("無法儲存清單", "Cannot save playlist"),
            "上一个" => ("上一個", "Previous"),
            "下一个" => ("下一個", "Next"),
            "打乱" => ("隨機排序", "Shuffle"),
            "列表循环" => ("清單循環", "Loop all"),
            "清除其他" => ("清除其他", "Keep current"),
            "列表为空" => ("清單為空", "Your playlist is empty"),
            "拖入视频或点击添加" => {
                ("拖入影片或點選新增", "Drop videos here or select Add")
            }
            "关闭  L" => ("關閉  L", "Close  L"),
            "已经是第一项" => ("已是第一項", "First video"),
            "已经是最后一项" => ("已是最後一項", "Last video"),
            "播放" => ("播放", "Play"),
            "快捷键" => ("快捷鍵", "Keys"),
            "设置" => ("設定", "Settings"),
            "设置  F4" => ("設定  F4", "Settings  F4"),
            "默认播放器" => ("預設播放器", "Defaults"),
            "打开视频" => ("開啟影片", "Open video"),
            "将视频拖放到这里" => ("將影片拖放到這裡", "Drop videos here"),
            "无法播放此文件，请检查文件或尝试其他视频" => (
                "無法播放這個檔案，請嘗試其他影片",
                "Cannot play this file. Try another video.",
            ),
            "就绪" => ("就緒", "Ready"),
            "{\\b1}快捷键与设置" => ("{\\b1}快捷鍵與設定", "{\\b1}Keyboard shortcuts"),
            "关闭  F1" => ("關閉  F1", "Close  F1"),
            "关闭  F4" => ("關閉  F4", "Close  F4"),
            "播放 / 暂停" => ("播放 / 暫停", "Play / pause"),
            "前后跳转" => ("前後跳轉", "Seek"),
            "音量" => ("音量", "Volume"),
            "全屏" => ("全螢幕", "Fullscreen"),
            "载入字幕" => ("載入字幕", "Add subtitles"),
            "切换字幕" => ("切換字幕", "Cycle subtitles"),
            "切换音轨" => ("切換音軌", "Cycle audio"),
            "调整倍速" => ("調整速度", "Playback speed"),
            "播放信息" => ("播放資訊", "Playback info"),
            "键盘操作时隐藏工具栏" => {
                ("鍵盤操作時隱藏工具列", "Hide controls on keyboard input")
            }
            "键盘操作时显示工具栏" => {
                ("鍵盤操作時顯示工具列", "Show controls on keyboard input")
            }
            "无法保存设置，仅本次生效" => (
                "無法儲存設定，僅本次生效",
                "Could not save settings. Applied for this session.",
            ),
            "分辨率" => ("解析度", "Resolution"),
            "解码" => ("解碼", "Decoder"),
            "软件" => ("軟體", "Software"),
            "源帧率" => ("原始幀率", "Source FPS"),
            "输出丢帧" => ("輸出掉幀", "Dropped"),
            "工作集" => ("工作集", "Memory"),
            "打开" => ("開啟", "Open"),
            "音轨" => ("音軌", "Audio"),
            "字幕" => ("字幕", "Subs"),
            "＋  载入外挂字幕" => ("＋  載入外掛字幕", "+  Add subtitles"),
            "关闭字幕" => ("關閉字幕", "Subtitles off"),
            "循环切换全部轨道" => ("循環切換全部軌道", "Cycle all tracks"),
            "没有音轨" => ("沒有音軌", "No audio tracks"),
            "字幕偏移" => ("字幕偏移", "Subtitle delay"),
            "界面语言" => ("介面語言", "Language"),
            "主题" => ("主題", "Theme"),
            "浅色" => ("淺色", "Light"),
            "深色" => ("深色", "Dark"),
            "跳转步长" => ("跳轉間隔", "Seek interval"),
            "记住播放位置" => ("記住播放位置", "Resume playback"),
            "记住音量" => ("記住音量", "Remember volume"),
            "单片循环" => ("單片循環", "Loop video"),
            "键盘隐藏工具栏" => ("鍵盤隱藏工具列", "Hide bar on keys"),
            "无法载入字幕" => ("無法載入字幕", "Cannot load subtitles"),
            "无法打开视频文件" => ("無法開啟影片", "Cannot open video"),
            "无法打开视频。" => ("無法開啟影片。", "Could not open video."),
            "选择字幕" => ("選擇字幕", "Select subtitles"),
            "所有文件" => ("所有檔案", "All files"),
            "视频" => ("影片", "Video"),
            "zPlayer · 默认播放器" => ("zPlayer · 預設播放器", "zPlayer · Default player"),
            "取消注册提示" => (
                "請先在 Windows 設定改用其他播放器。確定取消註冊嗎？",
                "Select another default in Windows first. Unregister zPlayer?",
            ),
            "注册提示" => (
                "是 — 註冊影片格式並開啟 Windows 預設應用程式。請搜尋 zPlayer 並確認需要的格式。\n\n否 — 取消目前使用者的註冊。\n\n取消 — 保持不變。",
                "Yes — Register video formats and open Default Apps. Choose zPlayer for the extensions you want.\n\nNo — Unregister zPlayer for this user.\n\nCancel — Keep current settings.",
            ),
            _ => return text,
        };
        if self == Self::Hant { tw } else { en }
    }
}
