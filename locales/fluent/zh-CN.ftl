# Simplified Chinese strings for the analysis subcommands.
# Generated from src/modules/commands/text.rs. Keep the two in sync.

kind_thunderstorm = 雷暴
kind_snow = 雪
kind_rain = 雨
kind_fog = 雾
kind_clear = 晴
kind_cloudy = 多云
kind_overcast = 阴
tag_hot = 炎热
tag_cold = 寒冷
tag_windy = 大风
tag_strong_uv = 紫外线强
tag_night = 夜间
reason_forbidden = 天气不适合
reason_needs_day = 仅限白天
reason_needs_night = 仅限夜间
reason_too_short = 时段太短
reason_blocked = 不可行：{ "{" }{ "}" }
feels = 体感 { "{" }{ "}" }–{ "{" }{ "}" } · 最大风速 { "{" }{ "}" }
attribution = 天气数据来自 Open-Meteo.com
plan_header = 计划 · { "{" }{ "}" } · { "{" }{ "}" } 天 · 模型：{ "{" }{ "}" }
where_header = 排名 · { "{" }{ "}" } 天 · 模型：{ "{" }{ "}" }
where_not_loaded = 无法加载：
where_no_hours = 没有剩余的预报时段
where_none = 没有可排名的地点。
vs_header = 预报 · { "{" }{ "}" } 对比 { "{" }{ "}" }
vs_needs_two = vs 需要恰好两个地点。
vs_date = 日期
no_hours_for = { "{" }{ "}" } 没有剩余的预报时段。
agreement_needs_two = 模型一致性至少需要两个模型，例如 --models best_match,icon_seamless
agreement_header = 模型一致性（{ "{" }{ "}" } 个模型）：{ "{" }{ "}" }（{ "{" }{ "}" }%）
agreement_temperature = 气温
agreement_wind_speed = 风速
agreement_precip = 降水
agreement_wind_dir = 风向
agreement_weather = 天气代码
level_high = 高
level_mid = 中
level_low = 低
level_na = 数据不足
tui_help = ←/→ 切换地点 · a 切换活动（{ "{" }{ "}" }） · r 刷新 · q 退出
tui_error =  错误 
tui_could_not_load = 无法加载 { "{" }{ "}" }。
tui_when = 时段
tui_weather = 天气
tui_tags = 标签
tui_forecast = 预报
tui_plan_title =  计划 · { "{" }{ "}" } 
tui_daily_title =  每日 · { "{" }{ "}" } 
climate_header = 气候 · { "{" }{ "}" }
climate_baseline = 基准年份 { "{" }{ "}" }–{ "{" }{ "}" }（实测日数据）
climate_col_month = 月份
climate_col_high = 平均高温
climate_col_low = 平均低温
climate_col_precip = 平均降水
climate_col_years = 年数
climate_recent = 最近 30 天：{ "{" }{ "}" }（{ "{" }{ "}" }）
climate_recent_none = 最近 30 天：暂无观测数据
warmer = 高于常年
cooler = 低于常年
climate_heat = 高温时段，最近 365 天（日最高至少 { "{" }{ "}" }，连续 { "{" }{ "}" } 天以上）
climate_cold = 低温时段，最近 365 天（日最低至多 { "{" }{ "}" }，连续 { "{" }{ "}" } 天以上）
climate_none = 无
days_unit = 天
enso_header = 厄尔尼诺 · 海洋尼诺指数（NOAA CPC）
enso_latest = 最新季节：{ "{" }{ "}" } { "{" }{ "}" } · ONI { "{" }{ "}" } · { "{" }{ "}" }
enso_col_season = 季节
enso_col_oni = ONI
enso_col_phase = 阶段
enso_episodes = 连续 5 季及以上的事件，最近 10 个
enso_none = 无
phase_el_nino = 厄尔尼诺
phase_la_nina = 拉尼娜
phase_neutral = 中性
enso_seasons = 季
enso_source = 数据来源：NOAA CPC oni.ascii.txt
lesson_pick = 选择一个模块
lesson_quit = 退出
lesson_unknown = 未知模块“{ "{" }{ "}" }”。可用模块：{ "{" }{ "}" }。
lesson_list = 教程模块：
lesson_hint = 运行 `wthrr tutorial <模块>` 阅读单个模块。
tui_button_days = 天数
tui_button_models = 模型
tui_button_refresh = 刷新 (r)
preset_list = 预设：
preset_tag_builtin = 内置
preset_tag_saved = 已保存
preset_none = 没有预设。
preset_applied = 已将“{ "{" }{ "}" }”应用到 { "{" }{ "}" }。
preset_saved = 已将“{ "{" }{ "}" }”保存到 { "{" }{ "}" }。
weekdays-0 = 周一
weekdays-1 = 周二
weekdays-2 = 周三
weekdays-3 = 周四
weekdays-4 = 周五
weekdays-5 = 周六
weekdays-6 = 周日
months-0 = 1月
months-1 = 2月
months-2 = 3月
months-3 = 4月
months-4 = 5月
months-5 = 6月
months-6 = 7月
months-7 = 8月
months-8 = 9月
months-9 = 10月
months-10 = 11月
months-11 = 12月
lessons-0 =
    概览
    功能：wthrr 在终端中显示天气，并把预报用于出行规划：活动、地点、气候和 ENSO。
    原理：各命令都读取 Open-Meteo 的同一份逐时预报，因此结果在各命令之间保持一致。
    操作：wthrr tutorial plan，wthrr tutorial config
lessons-1 =
    plan：按小时预报规划活动
    功能：把接下来的若干小时按相似天气分段，并为每个活动给每段打分。
    原理：每小时根据体感温度和风速打分。禁止的天气会让活动不可用。短于最短时长的段落会减半分数，而不是被删除。
    设置：[analysis] 中的模型和阈值。[[analysis.activities]] 用于添加或修改活动。
    操作：wthrr plan Berlin -a run,cycle --confidence
lessons-2 =
    vs：两个地点并排比较
    功能：比较两个地点的每日预报。
    原理：两个地点使用相同的模型和天数，因此差异来自地点本身，而不是设置。
    操作：wthrr vs Berlin Paris -d 5
lessons-3 =
    where：按活动为地点排名
    功能：根据各地点在某个活动上的最佳时段，对多个地点排序。
    原理：每个地点取其最佳段落的分数，再按分数排序。加载失败的地点会单独列出。
    设置：[places] 中的简称可在任何接受地点的地方使用。
    操作：wthrr where home work -a cycle
lessons-4 =
    climate：气候平均与近期距平
    功能：显示基准期的月平均值，比较最近 30 天与基准期的差异，并列出最近 365 天的高温和低温持续期。
    原理：气候平均值是基准年的平均。距平是近期值减去平均值。持续期是超过阈值的连续天数。
    设置：--from 和 --to 选择基准年（默认 1991 到 2020）。-u 和 -l 只影响本次运行。
    操作：wthrr climate Berlin --from 1991 --to 2020
lessons-5 =
    enso：厄尔尼诺与拉尼娜状态
    功能：显示 NOAA 海洋尼诺指数的最新数值、每个季节的阶段，以及近期事件。
    原理：该指数是尼诺 3.4 区海表温度距平的三个月平均。0.5 或以上为厄尔尼诺，-0.5 或以下为拉尼娜，其间为中性。
    设置：--last 设置显示的季节数（1 到 200）。
    操作：wthrr enso --last 12
lessons-6 =
    serve：本地 JSON 接口
    功能：运行一个 HTTP 服务，提供 plan 和 where 的 JSON 接口。
    原理：只接受 GET 请求，默认监听 127.0.0.1。没有登录验证，因此请只在本机使用，或放在你自己的保护之后。
    设置：-p 或 --port 设置端口（默认 8787）。--bind 设置地址。
    操作：运行 wthrr serve，然后打开 http://127.0.0.1:8787/api/plan?place=Berlin&days=2
lessons-7 =
    tui：交互式终端界面（需使用 --features tui 编译）
    功能：以标签页显示地点，显示所选活动的规划和每日预报。
    原理：启动时加载预报。按钮只设置下一次刷新的参数，按 r 或刷新按钮才会加载。
    设置：[tui] 中的主题，以及 [tui.buttons] 用于显示或隐藏每个按钮并设置其选项。
    操作：按键：← → 或 Tab 切换地点，a 切换活动，r 刷新，q 退出。点击“天数”或“模型”可修改下一次刷新的参数。
lessons-8 =
    presets：保存的设置组合
    功能：预设是一组配置值（如模型、活动和按钮），可以一步应用。
    原理：应用预设只改变它所设置的键。列表会被替换而不是合并。内置预设有 minimal 和 full。你自己的预设是 wthrr.toml 旁 presets 文件夹中的 TOML 文件。
    操作：wthrr preset list，wthrr preset apply minimal，wthrr preset save mine
lessons-9 =
    activities：评分规则
    功能：每个活动都有禁止天气、日照时段、最短时长，以及温度和风速理想范围等规则。
    原理：分数范围为 0 到 100，显示为 0 到 5 星。出现禁止天气的小时会被阻止，分数为 0。
    设置：[[analysis.activities]] 用于添加活动、按 id 修改内置活动，或用 disabled = true 移除。
    操作：添加 kayak 之后，运行 wthrr plan -a kayak
lessons-10 =
    consensus：模型之间的一致程度
    功能：比较同一时段的各个预报模型，并报告它们的吻合程度。
    原理：一致性反映模型彼此吻合的程度，而不是预报是否正确。多个模型一致通常意味着预报比较稳定。至少需要两个模型。
    设置：analysis.models 列出要比较的模型。
    操作：wthrr plan --confidence -m best_match,icon_seamless
lessons-11 =
    config：文件与优先级
    功能：设置保存在 weathercrab 配置文件夹中的 wthrr.toml。
    原理：wthrr 先读取 wthrr.toml，其次是旧版 wthrr.ron，最后是内置默认值。能读取的 RON 文件会迁移为 TOML 并保留。-u 和 -l 等参数只影响本次运行。
    设置：[places] 为地址设置简称。[aliases] 为命令行设置别名，例如 morning = "plan Home -d 1"。
