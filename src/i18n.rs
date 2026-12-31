use crate::settings::Language;
impl Language {
    pub fn tr(self, text: &str) -> &str {
        if self == Self::Hans {
            return text;
        }
        let (tw, en) = match text {
            "主页" => ("首頁", "Home"),
            "外观与播放" => ("外觀與播放", "Appearance & playback"),
            "播放与字幕" => ("播放與字幕", "Playback & subtitles"),
            "媒体文件" => ("媒體檔案", "Media"),
            "配色文件" => ("配色檔案", "Skin folder"),
            "配色已刷新" => ("配色已重新整理", "Colors reloaded"),
            "无法打开配色文件夹" => ("無法開啟配色資料夾", "Cannot open the skin folder"),
            "无法读取配色文件" => ("無法讀取配色檔案", "Cannot read skin.ini"),
            "拖入多个文件可创建播放列表" => (
                "拖入多個檔案可建立播放清單",
                "Drop multiple files to create a playlist",
            ),
            "直接读取解码表面，画面异常时请关闭" => (
                "直接讀取解碼表面，畫面異常時請關閉",
                "Read decoder textures directly. Disable if artifacts appear.",
            ),
            "硬解队列" => ("硬解佇列", "GPU queue"),
            "默认" => ("預設", "Default"),
            "低延迟" => ("低延遲", "Low latency"),
            "省显存" => ("省顯示記憶體", "Low memory"),
            "重启后生效，出现卡顿时请恢复默认队列" => (
                "重啟後生效，出現卡頓時請恢復預設佇列",
                "Restart to apply. Restore Default if playback stutters.",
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
            "更新已就绪" => ("更新已就緒", "Update ready"),
            "安装会中断当前播放，完成后自动重启 zPlayer。" => (
                "安裝會中斷目前播放，完成後自動重啟 zPlayer。",
                "Playback will stop and zPlayer will restart.",
            ),
            "安装并重启" => ("安裝並重啟", "Install & restart"),
            "稍后" => ("稍後", "Later"),
            "定位当前项" => ("定位目前項目", "Show current"),
            "播放列表" => ("播放清單", "Playlist"),
            "添加到列表" => ("新增到清單", "Add to playlist"),
            "添加" => ("新增", "Add"),
            "保存列表" => ("儲存清單", "Save list"),
            "请先单独打开一个文件" => {
                ("請先單獨開啟一個檔案", "Open a single file first")
            }
            "无法读取文件夹" => ("無法讀取資料夾", "Cannot read this folder"),
            "没有后续文件" => ("沒有後續檔案", "No later files in this folder"),
            "列表已更改" => ("清單已更改", "Playlist changed"),
            "接着播放" => ("接著播放", "Play next"),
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
            "键盘快捷键" => ("鍵盤快速鍵", "Keyboard shortcuts"),
            "播放 / 暂停" => ("播放 / 暫停", "Play / pause"),
            "前后跳转" => ("前後跳轉", "Seek"),
            "已暂停" => ("已暫停", "Paused"),
            "正在播放" => ("正在播放", "Now playing"),
            "静音" => ("靜音", "Muted"),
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
            "迷你模式需要视频" => ("迷你模式需要影片", "Mini mode requires video"),
            "F7 无边框   F8 迷你   F9 置顶" => (
                "F7 無邊框   F8 迷你   F9 置頂",
                "F7 Borderless   F8 Mini   F9 Pin",
            ),
            "没有可切换的显示器" => ("沒有可切換的顯示器", "No other display available"),
            "请先恢复窗口大小" => (
                "請先還原視窗大小",
                "Exit fullscreen or restore the window first",
            ),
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
            "独立偏移需要 mpv 0.38+" => (
                "獨立偏移需要 mpv 0.38+",
                "Independent delay requires mpv 0.38+",
            ),
            "第二字幕" => ("第二字幕", "Second subtitle"),
            "字幕底色" => ("字幕底色", "Background"),
            "需要两条字幕" => (
                "請先開啟字幕並載入兩條字幕",
                "Enable subtitles and load two tracks",
            ),
            "第二字幕已关闭" => ("第二字幕已關閉", "Second subtitle off"),
            "字幕底色已开启" => ("字幕底色已開啟", "Subtitle background on"),
            "字幕底色已关闭" => ("字幕底色已關閉", "Subtitle background off"),
            "没有字幕" => ("沒有字幕", "No subtitles"),
            "音轨已关闭" => ("音軌已關閉", "Audio off"),
            "没有音轨" => ("沒有音軌", "No audio tracks"),
            "逐帧后退 / 前进" => ("逐格後退 / 前進", "Step frames"),
            "回到开头" => ("回到開頭", "Go to start"),
            "字幕大小" => ("字幕大小", "Subtitle size"),
            "重置字幕" => ("重設字幕", "Reset subtitles"),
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
            "让 zPlayer 出现在视频和音乐播放器列表中。" => (
                "讓 zPlayer 出現在影片與音樂播放器清單中。",
                "Add zPlayer as a video and music player.",
            ),
            "添加后，请在 Windows 默认应用中选择 zPlayer。" => (
                "新增後，請在 Windows 預設應用程式中選擇 zPlayer。",
                "Then select zPlayer in Windows Default apps.",
            ),
            "移除关联？" => ("移除關聯？", "Remove file associations?"),
            "zPlayer 将从视频和音乐播放器列表中移除。" => (
                "zPlayer 將從影片與音樂播放器清單中移除。",
                "Remove zPlayer from video and music choices.",
            ),
            "请先在 Windows 中选择其他默认播放器。" => (
                "請先在 Windows 中選擇其他預設播放器。",
                "Choose another default player in Windows first.",
            ),
            "添加或修复" => ("新增或修復", "Add or repair"),
            "移除关联" => ("移除關聯", "Remove"),
            "确认移除" => ("確認移除", "Remove"),
            "已移除关联" => ("已移除關聯", "File associations removed"),
            "取消" => ("取消", "Cancel"),
            "关闭" => ("關閉", "Close"),
            "未能完成操作" => ("無法完成操作", "Could not complete action"),
            "发现其他同名应用，未修改关联格式。" => (
                "已有同名應用程式，未修改關聯。",
                "Another app uses this name. No changes made.",
            ),
            "请从已关联格式的 zPlayer 目录中取消关联。" => (
                "請從原來設定關聯的 zPlayer 目錄中取消關聯。",
                "Remove associations from the original zPlayer folder.",
            ),
            "已添加视频和音乐格式。请在 Windows 设置 → 应用 → 默认应用 中搜索 zPlayer。" => {
                (
                    "已新增格式。請在 Windows 預設應用程式中搜尋 zPlayer。",
                    "Formats added. Find zPlayer in Windows Default apps.",
                )
            }
            _ => return text,
        };
        if self == Self::Hant { tw } else { en }
    }
}
