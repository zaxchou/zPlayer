# 在线搜索字幕

适用于 1.5.0 候选版本。1.4.4 不含在线搜索。下方历史样本与服务可用性记录仅代表当时的测试。

## 怎么用

打开本地视频，点击 **字幕 → 在线搜索字幕**。无需注册、选择来源或填写密钥。点击候选字幕才会下载并切换，按 Esc 或返回可取消。换片或取消后，旧结果不能给新视频添加字幕。

- 先按视频指纹找字幕。中文界面先查中文，其他语言先查英文。射手的中文指纹查无结果时，先看本机有没有标为中文、片名和版本匹配的字幕，再尝试另一种语言。同一轮只计算一次搜索。
- 在线找不到或服务出错时也会检查本地。查找范围为当前目录的前 512 项，以及其中最多 4 个名为 Subs、Subtitles 或「字幕」的子目录（每个最多 128 项，不深入下一级），尝试找出和影片匹配、文件名稍有不同的外挂字幕。只列为「本地字幕」，不会自动加载或修改原文件。
- 点击「按片名查找」即可在播放器内补搜。指纹只找到英文时也能继续查。文件名只含短代号和数字时，也会尝试读取视频里的标题。比如 `三体第1季第09集.1080p.mkv` 会整理成 `三体 S01E09`。不含年份的电影可用文件内的四位年份补充片名。先看清搜索词，再决定是否发送。
- 本次运行内连续 3 次搜索没有候选，才显示「试试更多方式」。可以换网站查找，或直接载入已有的字幕。找到候选就清零。断网、服务错误、取消、换片丢弃的结果、打开字幕包和搜索中的重复点击都不累计。退出播放器后不保存次数。
- 点击网页搜索会打开外部浏览器。网页结果需自行下载，再用 Ctrl+S 载入。字幕网站的可用性和内容会变化。

## 数据与可选来源

打开影片或展开字幕菜单不会触发在线搜索。查询不上传视频、音频、原文件名字段或目录路径。指纹仍可能识别影片，整理后的搜索词也可能含个人信息，私人视频建议只用本地字幕。已经发出的请求可能仍会完成并消耗额度。

| 来源 | 发送内容 | 触发方式 |
| --- | --- | --- |
| 射手 | 4 段各 4 KiB 计算的指纹和固定占位文件名 | 点击在线搜索后使用，无需配置 |
| OpenSubtitles | 文件大小和首尾各 64 KiB 计算的指纹 | 仅当已设置 `ZPLAYER_OPENSUBTITLES_KEY` 且射手无结果或出错时启用，仅接受明确标记指纹匹配的结果 |
| ASSRT | 整理后的片名，可能包含年份或季集号 | 已设置 `ZPLAYER_ASSRT_TOKEN` 时主动点击「按片名查找」，字幕包需再选具体文件 |
| Wikimedia Commons | 片名关键词 | 点击「按片名查找」后检索公开字幕，优先界面语言，其次英文。相同语言的数字区分不同候选 |
| Cinemeta 与 OpenSubtitles v3 公共插件 | 片名、电影或剧集类别，随后发送解析出的作品 ID 和季集号。选中后按文件 ID 下载 | 中文界面主动按片名查找，Commons 没有优先中文候选时补搜。剧集详情遇到 307 时仅用同一数字作品号在 cinemeta-live.strem.io 重试一次，不读取跳转地址。使用 v3-cinemeta.strem.io、opensubtitles-v3.strem.io 和限定的 subs 数字子域名，无需用户密钥 |
| [TVmaze](https://www.tvmaze.com/api) | 剧名，必要时再用节目 ID 查别名 | 中文按片名搜索遇到同名、译名或罗马音时核对作品。使用 [CC BY-SA](https://creativecommons.org/licenses/by-sa/4.0/) 目录数据，查询时匹配名称及作品 ID |
| [Anime-Kitsu](https://anime-kitsu.strem.fun) | 整理后的剧名 | 普通目录没有确定作品、含集号且有总集数、东亚文字或部分罗马音线索时才补查。仅核对别名，字幕仍从原有来源下载 |
| [ANI.ZIP](https://api.ani.zip/) | 单个已有的 IMDb 作品号 | 中日文剧名未确认且目录只有一个项目时，核对动画类型、原名或中译名、首播年份和作品号。不用该目录推断季集号 |
| [Wikidata](https://www.wikidata.org/wiki/Wikidata:Licensing) | 剧名、搜索语言和精确匹配的条目号 | 常用目录无法确认中日文剧名时补查 CC0 数据，电视剧和电视动画与漫画、单季、电影分开。核对首播年份、英文名、IMDb 作品号和具体集号 |
| [H-BBR](https://github.com/H-BBR/SubtitlesRepository)、[TSDM](https://github.com/tsdm39/sub)、[CheeseAni 与新Sub](https://github.com/CheeseAni/CheeseAni-SubRepository)、[smzase](https://github.com/smzase/smzase_sub)、[云电](https://github.com/CESubs/Subtitles)、[bipy 整理的蓝光版字幕](https://github.com/bipy/Anime-Subtitles) | 固定仓库版本和正篇 ASS 文件的路径 | 中文片名搜索中，已核实的少数季集有额外候选。列表在本机生成，点选后可能从 raw.githubusercontent.com 下载，包括首项失败时的同版备选。无需 GitHub 账号 |
| [TheSubtitleDB](https://api.thesubtitledb.org/integrations/stremio/configure) | 电影或剧集 ID、季集号、语言偏好，选中后下载 WebVTT | 中文按片名搜索，主来源缺少可选版本或未返回优先语言时补搜。用公开配置，不附个人密钥 |
| [RosettaSubs](https://rosettasubs.mwatney.com/configure) | 已确定的 IMDb 编号、季集号、固定的中文查询配置。下载也经过该公共服务 | 中文按片名搜索正篇剧集时，前两个插件合计至多一项才补查。仅接受标记为 SubDL 的中文结果，关闭 AI 翻译，不需要账户或个人密钥 |
| Internet Archive | 片名或剧名和季集号 | 按片名搜索无其他结果时尝试。仅限标记为公有领域或 CC0 的档案。在本机对照文件大小和字幕所属视频，不发送大小。Auto 表示档案馆已有的自动字幕 |
| ASSRT 和 OpenSubtitles 网页 | 界面上显示的搜索词全文，长片名可能省略显示 | 主动点击带外链箭头的按钮 |

按片名查找会排除可识别的年份、季集冲突。中文搜索还会在本地对比文件名与字幕版本。文件名明确写有院线版、加长版、导演剪辑版、最终剪辑版、未分级版或未删减版时，只保留同样标明该版本的候选。版本信息不足可能导致结果为空。没有指定剪辑时，优先选没有特殊剪辑标记的字幕。BluRay、WEB-DL 等片源信息用于排序，不能证明剪辑相同。语言和版本筛选仍无法保证逐句同步。

日漫、剧集可识别“第二季第三集”、Season 2 Episode 3、S02.E03 和 2x03。仅有总集号时，按 Cinemeta 正篇目录换算，跳过第 0 季，不跨越已发现的集号断档。明确季号优先。支持混用 `S02 第03話`。疑似半集、合集或目录里有重复集号、播出时间倒序时，不猜正篇集号。新目录须有唯一匹配的电视动画，并经 Cinemeta 交叉核实。各地分季和合并集仍可能不同。同名作品会用第二目录核对优先结果，请查看显示的原名、年份和季集。

按片名选取中文候选前，需等播放器读出片长。片长未知时先拒绝载入，可等视频开始播放再试。点击中文首选时，若正文、格式或片长明显不符，自动尝试至多三个剪辑标记相同的其他中文候选。优先留一个位置给其他来源。同一目录的多个镜像合并考虑，重复文件和粤语配音字幕不会阻止补搜。同一来源的前三版都不合适时，再试列表另一端的版本。明确点选其他版本时不替换。片长只在本机使用。中文正文允许同屏日中双语，不能保证翻译质量或每一集都正确。公开服务的第三方分发许可、长期可用性和额度需在发布前核实。

RosettaSubs 的单集字幕需同时核对作品号、返回的季集号和发布名中的季集号。缺少单集标记的整季包不会单独列出。只有当 TheSubtitleDB 的首选文件有足够的时间信息但未通过中文检查，且备选字幕的前、中、后三段时间轴均能相互印证时，才可能作为备选载入。两个来源可能转载同一份字幕，时间轴相符也不保证内容一致。

开启记住播放位置时，成功加载有明确字幕组的剧集字幕后，下次遇到同剧、同季、同一界面语言的同等候选，会优先显示之前用过的字幕组。这个偏好不能跳过剪辑、语言和时间轴校验。配置目录的 `subtitle-preferences-v1` 仅保存最多 32 组哈希值，最多 1088 字节。未保存明文片名、路径、字幕正文或账号，但哈希值仍可能被关联到作品。关闭续播后停用读写，已有文件保留，退出后可手动删除。

### 字幕组来源与核验

内测索引收录 6 个仓库的 32 部日漫，共 475 集。播放器按需请求单个文件，保留原署名，不分发字幕包。使用时请遵守原作者及联合制作者的条款。正式发布前仍需核实第三方授权，特别是非商业使用、禁止演绎、署名和二次分发限制。

- [氢气烤肉架字幕组授权](https://github.com/H-BBR/SubtitlesRepository/blob/ef5c567e80b60737f928a4a4fa64ee2ad20cee39/LICENSE.md) 与 [TSDM 的 CC BY-NC-SA 4.0 声明](https://github.com/tsdm39/sub/blob/771e8bfd8a46280e6c5144f16b4b45a5a18a1aff/README.md)
- [CheeseAni 字幕仓库](https://github.com/CheeseAni/CheeseAni-SubRepository) 及 [许可说明](https://github.com/CheeseAni/CheeseAni-SubRepository/blob/bb049b1541bb0f3cac85e195ae68321fc95cf3fe/LICENSE)，包括新Sub与合作作品
- [smzase 的 CC BY-NC-ND 4.0 声明](https://github.com/smzase/smzase_sub/blob/681c67aee27e412540bf247bd797914174b42575/README.md)，包括 Meiko、Billion Meta Lab 合作作品
- [云电字幕组发布仓库](https://github.com/CESubs/Subtitles) 及 [仓库许可](https://github.com/CESubs/Subtitles/blob/cd559ab2403b606230c332066b70ff5059d458b7/LICENSE)
- [bipy 蓝光版字幕整理仓库的来源声明](https://github.com/bipy/Anime-Subtitles/blob/80b58691fd0831145f8906832d824f0cb3e5abd7/README.md)。该仓库说明为自用备份，字幕仍归原制作者所有。当前只作未发布的开发验证，上游公开可访问不代表已授权再分发。

《白箱》按 2014 年电视版核对，排除剧场版和附赠动画。《虫师》第一季 26 集和续章 20 集分开处理。续章使用连续集号，单独编号的后半季不凭集号猜测。《奇诺之旅》有 2003 和 2017 两版，建议文件名带年份，如 `Kino no Tabi 2003 S01E07.mkv`。缺少年份和明确版本标记时不猜版本。目前没有为这部作品收录经核验的在线中文字幕。

在已有的同目录字幕查找中，以上三部作品支持跨语言文件名。例如，`奇诺之旅 2003 S01E07.chs.ass` 可作为上例的候选。字幕文件本身也要能确认版本和集号。中文检索下加载跨语言候选时另检查内容、片长和对白分布，不会把本地文件名或字幕正文发到网上。

只收录能核对作品编号、名称、首播年份和季集的正篇。遇到同名冲突、未校对稿、单独的片头片尾、剧场版或超过 2 MiB 的文件，放弃这条候选。集号不可从相邻集推断。下载后先检查固定路径及原始内容校验值，再检查片长和中文分布。中日双语 ASS 按可见换行分开判断，同一时间的重复特效只计一次。每个三分段至少有 12 条含中文常用词的有效对白，占该段时间点至少四分之一，全片至少 60 条。通过这些检查仍可能遇到不同剪辑造成的时间差。

维护者在 [集数表](../src/online/fansub/catalog.rs) 中固定仓库提交，路径中的 `#` 仅替换为两位集号。校验值取未经转码文件的 MD5 前 16 个十六进制字符，用于检测错集和截断。零值表示排除该集。每次扩充都应复核上游声明、剧集元数据、原始文件和误配用例。

- `cargo test --locked verify_release_index -- --ignored --nocapture` 核对目录、季集和每套文件名规则下的一个非首集。设置 `ZPLAYER_VERIFY_ALL=1` 可联网逐集核验。GitHub 仓库树 API 仅供开发测试。
- `ZPLAYER_RELEASE_FILES=/path/to/files cargo test --locked review_local_releases -- --ignored --nocapture` 离线复核字幕原件及同季错集拒绝。文件名为 `作品编号-季号-集号.ass`，例如 `tt2575684-5-2.ass`。测试使用估计片长，播放时使用实际媒体时长。

## 自动对时

点击下载后，若来源未指定非零偏移，程序会尝试对照同名 SRT、VTT、ASS 外挂字幕、普通 MP4 内嵌的 tx3g 文字轨，或带完整索引的 MKV 内嵌文字轨。不读取图形字幕。一次点选至多取四条内嵌参照轨，并在备选间复用。按片名获取的中文候选遇到可靠的内嵌对白轨时，须通过时间轴核验。影片至少 6 分钟，参照轨至少 90 个起点，覆盖前后四分之一且每个三分段至少 15 个起点，才会触发这项强校验。没有吻合的时间轴或可靠证据冲突时拒配。没有可靠内嵌轨时仍会检查语言、片长和版本，不能据此保证同步。至少需要 24 条时间点并跨越 90 秒。前、中、后三段均吻合才修正。支持约 ±30 秒固定偏移、常见 23.976、24、25 帧率转换，变速只作用于临时 SRT 或简单 WebVTT。固定偏差不足 400 毫秒时不改。多个可靠参照彼此冲突时放弃。

对于同一帧率、对白间隙有增加或删减的剪辑，优先使用本机文字轨。最少需要 120 个下载字幕起点、96 个参照起点和 3 分钟跨度。每 40 条对白检查一次局部偏移，窗口间隔 20 条，至少六成窗口可信。每段重新验证，最多处理 6 个剪辑点。切点不明、短片段证据不足或调整后跨段重叠时放弃分段改写。仅写临时 SRT 或简单 WebVTT，不增删对白。无法恢复剪掉的台词，对同时变速的长片，也会尝试常见帧率换算后再定位剪辑点。至少需要 180 个字幕起点、120 个参照起点和 10 分钟跨度。存在多种冲突解释时停止改写。

按片名下载的 Commons 或公共插件中文字幕没有可靠参照时，在后台尝试从本地视频读取前、中、后三段各 90 秒的立体声音频，只在内存中计算。不录音、不上传、不需要 AI 模型。立体声混音利用左右声道差异削弱背景配乐，近似单声道时沿用能量法。至少 60 条有效字幕、跨度 450 秒以上，取三个互不重叠的片段。后台采样设 6 秒预算，在 ±12 秒内寻找偏移，三段估计差距超过 350 毫秒、峰值不明显、或偏移不足半秒就维持原状。换片、当前音轨或字幕不一致、手动调整延迟时不应用旧结果。提示“字幕已自动同步”表示已调整。字幕菜单可再次微调延迟。配乐、片头、不同剪辑仍可能影响准确度。

## 开放片源回归

把下列链接中的原名文件放入空目录。设置环境变量 `ZPLAYER_SUBTITLE_FIXTURES` 指向该目录，关闭个人字幕来源，运行 `cargo test --locked open_release_playback -- --ignored --nocapture`。仅测试目录里已有的指定文件。完整测试会输出 `verified 5 files`。联网读取公开片名和字幕，需 libmpv 2.x。请勿把私人视频改成这些名称。

| 片源 | 文件 | 本轮按片名搜索的首选字幕 |
| --- | --- | --- |
| [Elephants Dream](https://archive.org/details/ElephantsDream) | ed_1024.mp4 | 简体中文 |
| [Sintel](https://archive.org/details/Sintel) | sintel-2048-stereo_512kb.mp4 | 简体中文 |
| [Tears of Steel](https://archive.org/details/Tears-of-Steel) | tears_of_steel_720p.mp4 | 英文 |
| [Dragnet · The Big Seventeen](https://archive.org/details/TheBigSeventeen) | drag_ep018_11-06-52_The_Big_Seventeen_512kb.mp4 | 英文自动字幕 |
| [Dragnet · The Big Will](https://archive.org/details/DragnetTheBigWill) | Dragnet-theBigWill.mp4 | 英文自动字幕 |

前 3 个来源是 Blender 开放电影，后两集是标记公有领域的同一部老剧。无密钥条件下，射手对这 5 个特定转码版本的中英文指纹查询均未命中。主动按片名查找后，前 3 部从 [Wikimedia Commons](https://commons.wikimedia.org/) 获得字幕，后两集从 [Internet Archive](https://archive.org/) 获得。测试通过 libmpv 对每个文件在 3 个时间点精确定位，核对帧时间、字幕起止时间和可见文本。时间戳显示测试不代表实际对白同步。测试不包含商业新片或日本番剧，样本用于开发和回归，不能据此推断总体命中率。

### 扩展回归

- 在独立目录使用 [His Girl Friday](https://archive.org/details/HisGirlFriday)、[Sherlock Holmes](https://archive.org/details/SherlockHolmes-TheCaseoftheCunninghamHeritage)、[蜘蛛与郁金香](https://archive.org/details/kumo-to-churippu-1943)、[桃太郎的海鹰](https://archive.org/details/momotaro-no-umiwashi-1943) 的指定 MP4（文件名见 src/online/fixtures.rs）。将 ZPLAYER_SUBTITLE_FIXTURES 指向该目录，运行 `cargo test --locked additional_releases -- --ignored --nocapture`。无结果时仅验证视频可定位，不能算字幕命中。
- `cargo test --locked live_chinese_index -- --ignored --nocapture` 按 48 条公开片名或季集词联网试查并校验首选文件。前 30 组用于回归，另加 18 组别名和跨季查询。用 `live_validation_set` 单独验证另 12 组。片长使用预设近似分钟数，输出记录未命中项和首选替换结果，不播放商业视频。
- ZPLAYER_TIMING_FIXTURES 指向 refs 目录。放入 ed、sintel、hgf 的中文 SRT 与同名内嵌英文 mov_text 轨的 MP4。把上面的四个真实视频放入与 refs 平级的 videos 目录。运行 `cargo test --locked -- --ignored --nocapture live_timing live_audio --test-threads=1`。运行前将 ZPLAYER_SUBTITLE_FIXTURES 重新指向最初 5 部影片的目录。前者对真实字幕注入时间差，后者使用 His Girl Friday 与 Elephants Dream 原片音轨，并检查错误搭配的 Tears of Steel。测试媒体和字幕均不随包分发。

另将 [活死人之夜](https://archive.org/details/night_of_the_living_dead_ipod)、[The Case of Lady Beryl](https://archive.org/details/SherlockHolmes-TheCaseofLadyBeryl) 与 [The Case of the Shy Ballerina](https://archive.org/details/SherlockHolmes-TheCaseoftheShyBallerina) 的 512kb MP4 放在独立目录，设置 ZPLAYER_SUBTITLE_FIXTURES 后运行 `cargo test --locked extended_releases -- --ignored --nocapture`。

## 独立样本与服务探测

- 双样本检索用 `cargo test --locked chinese_search -- --ignored --nocapture --test-threads=1 > search.log 2>&1`，再运行 `python3 tools/score_subtitles.py search.log scores.csv`。测试从 tests/subtitles 读取两组固定输入。heldout 是首次排查和回归用的 36 项，validation 是另选的 24 项。每个测试只把片名、预设片长交给检索代码。评分另查目标片名、年份和季集，不自动放宽别名。每次使用新日志，不合并重复检索。输出完整不代表命中或音画同步。
- shorts_playback 用 Internet Archive 的 superman_1941、Popeye_forPresident、Felix_BoldKingCole、bb_and_grampy 四部 512kb MP4。sindbad_playback 用 POPEYEMeetsSindbadTheSailor1936 的 MP4，同时提供全名副本，两次只计一部。charade_playback 用 Charade (1963).mp4。设置 ZPLAYER_SUBTITLE_FIXTURES 后加 `-- --ignored --nocapture` 运行，缺失或不完整的字幕要另记失败。
- live_segmented 使用 ZPLAYER_TIMING_FIXTURES 下 hgf.srt 和 cut.mp4。用《女友礼拜五》在 1862 秒处插入 7 秒静帧，删去原始 3400 至 3404 秒，内嵌相应调整过的英文 mov_text，中文保持不变。对照已知剪辑变换核验所有去重起点，并由 libmpv 在三个位置解码和读取字幕。
- 在开发机运行 `python3 tools/subtitle_health.py health.csv` 做一次探测。加 `--samples 30 --hours 24` 可保持前台运行每天取样一次。只检测固定公开样本，不读取个人媒体、账户或设置。射手检查候选，Cinemeta、TVmaze 和 Anime-Kitsu 检查目录，RosettaSubs 检查单集候选，另三项实际下载并检查字幕。empty、restricted、invalid、unavailable 均保留。no_measurement 表示监测本身缺失。缓存、网络区域与样本覆盖都会影响结果，探测成功不能外推为长期可用率。

### Dev16 补充回归

- `ZPLAYER_ARCHIVE_FIXTURES` 指向六部公版影片的目录。Internet Archive 条目标识依次为 TheSnowCreature、The_Triumph_of_Sherlock_Holmes、TortureShip、TheWomanCondemned、TheNutFarm、ThePhantomPlanet。使用各自的 512kb MP4，按 `src/online/fixtures.rs` 的 `archive_features` 片名和年份命名。运行 `cargo test --locked archive_features -- --ignored --nocapture`，分别记录解码、指纹、片名及中文字幕结果。测试运行成功只表示流程完成，空结果必须计为未命中。
- `ZPLAYER_REFERENCE_FIXTURE` 的 real.mp4 使用 The Snow Creature 视频流和该档案的英文转写。将原始 SRT 另存为 real.srt。把两位小数的时间戳补齐到毫秒，保存为 standard.srt，再用 FFmpeg 复制视频流并内嵌 mov_text。运行 `cargo test --locked embedded_evidence_fixture -- --ignored --nocapture` 验证已知偏移和错序反例。
- `ZPLAYER_TIMING_FIXTURES` 沿用上面的《女友礼拜五》样本，运行 `cargo test --locked edited_rate_fixture -- --ignored --nocapture` 测试变速和两处剪辑同时发生。人工变换只用于测量误差，不计入在线搜索成功率。

### Dev19 的 MKV 对时验证

中文候选载入时才读取 MKV 的 SeekHead、Info、Tracks 和 Cues，最多取四条 SRT、ASS、SSA 或 WebVTT 参照轨。不扫描音视频数据块。仅有视频关键帧索引、缺失 SeekHead、特殊时间基、强制字幕、加密或过大索引等情形可能没有可用证据，此时仍做原有的语言、版本和时长检查。

设置 `ZPLAYER_MKV_FIXTURES`。将上面的 real.mp4 和 cut.mp4 分别用 FFmpeg 的 `-map 0:v -map 0:s -c:v copy` 与 `-c:s srt` 或 `-c:s ass` 转封装为 snow.mkv 和 cut.mkv，另放入 standard.srt、hgf.srt，分别命名为 snow.srt 和 cut.srt。将 cut.mkv 另存为 edited.mkv，不给这个副本放同名字幕。分别执行 `cargo test --locked real_mkv_evidence -- --ignored --nocapture` 和 `cargo test --locked live_mkv_playback -- --ignored --nocapture`，检查错序拒绝、分段校正和三处实际显示。

## 发布前验证

- 用已知版本的影片和剧集核对指纹命中，另测改名、重编码、同名不同年份、不同剪辑版、季集错配及多文件字幕包。
- 分别记录有结果的比例，以及结果实际语言正确且开头、中段、结尾同步的比例。合成视频的空结果与模拟响应不计入命中率。
- 验证服务条款、实际下载域名和额度，在原生 Windows 上测试暂停、快进、切片、断网和低速下载，确认不会出现字幕串片。
- 本步骤没有 AI 模型或语音服务。下一阶段的离线识别应独立按需安装、可选模型目录、复用本地模型，并在任务结束后释放资源。

## 射手查询回归测试

在仓库根目录执行 `cargo test --locked shooter_live_lookup -- --ignored --nocapture`，可用[公开的测试指纹](https://github.com/YouCD/subtitle/blob/f60ff09b22bada5469403aadb41be4456291640b/pkg/shooter/shooter_test.go)检查真实查询。此测试默认跳过，手动执行会向射手发送该公开指纹，不读取用户视频，不下载字幕。服务端数据会变化，单个样本不代表整体命中率。

注意将四段指纹之间的分号编码为 `%3B`。同一个样本用原始分号提交时，服务返回 HTTP 200 和单字节 0xff，表面上和没有命中完全一样。编码后使用占位文件名也可命中，保留占位文件名即可。
