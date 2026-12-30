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
            "拖入多个文件可创建播放列表" => (
                "拖入多個檔案可建立播放清單",
                "Drop multiple files to create a playlist",
            ),
            "D3D11 零拷贝" => ("D3D11 零複製", "D3D11 zero-copy"),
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
            "拖入文件或点击添加" => (
                "拖入檔案或點選新增",
                "Drop video or music here or select Add",
            ),
            "关闭  L" => ("關閉  L", "Close  L"),
            "已经是第一项" => ("已是第一項", "First item"),
            "已经是最后一项" => ("已是最後一項", "Last item"),
            "播放" => ("播放", "Play"),
            "快捷键" => ("快捷鍵", "Keys"),
            "设置" => ("設定", "Settings"),
            "设置  F4" => ("設定  F4", "Settings  F4"),
            "关联格式" => ("關聯格式", "File types"),
            "打开文件" => ("開啟檔案", "Open file"),
            "拖入视频或音乐" => ("拖入影片或音樂", "Drop video or music here"),
            "无法播放此文件，请检查文件或尝试其他文件" => (
                "無法播放這個檔案，請嘗試其他檔案",
                "Cannot play this file. Try another file.",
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
            "片源" => ("片源", "Source"),
            "窗口" => ("視窗", "Window"),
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
            "退出时清空列表" => ("結束時清空清單", "Clear list on exit"),
            "退出时保存本地文件路径，下次启动恢复列表" => (
                "結束時儲存本機檔案路徑，下次啟動還原清單",
                "Local file paths will be saved to restore the list on launch",
            ),
            "无法清除上次列表" => ("無法清除上次清單", "Could not erase saved playlist"),
            "无法保存播放列表" => ("無法儲存播放清單", "Could not save playlist"),
            "单片循环" => ("單片循環", "Loop video"),
            "键盘隐藏工具栏" => ("鍵盤隱藏工具列", "Hide bar on keys"),
            "无法载入字幕" => ("無法載入字幕", "Cannot load subtitles"),
            "无法打开文件" => ("無法開啟檔案", "Cannot open file"),
            "无法打开文件。" => ("無法開啟檔案。", "Could not open file."),
            "选择字幕" => ("選擇字幕", "Select subtitles"),
            "所有文件" => ("所有檔案", "All files"),
            "视频和音乐" => ("影片與音樂", "Video and music"),
            "zPlayer · 关联格式" => ("zPlayer · 關聯格式", "zPlayer · File associations"),
            "请先在 Windows 中选择其他默认播放器。确定移除 zPlayer 的视频和音乐关联吗？" => {
                (
                    "請先在 Windows 選擇其他預設播放器。確定移除 zPlayer 的影片與音樂關聯嗎？",
                    "Choose other defaults in Windows first. Remove zPlayer's video and music associations?",
                )
            }
            "将 zPlayer 加入视频和音乐播放器候选列表？\n\n是  —  添加或修复关联格式并打开 Windows 设置。请分别在「视频播放器」和「音乐播放器」中选择 zPlayer，或搜索 zPlayer 按扩展名选择。\n\n否  —  移除 zPlayer 的格式关联。\n取消  —  保持不变。" => {
                (
                    "將 zPlayer 加入影片與音樂播放器候選清單？\n\n是 — 新增或修復關聯格式，開啟 Windows 設定。請分別選擇影片與音樂播放器，或搜尋 zPlayer 依副檔名設定。\n\n否 — 移除 zPlayer 的格式關聯。\n取消 — 保持不變。",
                    "Add zPlayer to your video and music player choices?\n\nYes — Add or repair file types and open Windows Settings. Choose zPlayer under Video player and Music player, or search for zPlayer to select individual extensions.\n\nNo — Remove zPlayer's file associations.\nCancel — Make no changes.",
                )
            }
            _ => return text,
        };
        if self == Self::Hant { tw } else { en }
    }
}
