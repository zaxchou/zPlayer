use crate::{
    Result,
    metrics::{Measurement, median},
};
use std::{collections::BTreeMap, fmt::Write};

pub struct Run {
    pub round: u8,
    pub profile: &'static str,
    pub play: bool,
    pub result: Result<Measurement>,
}

fn number(n: Option<f64>) -> String {
    n.map(|x| format!("{x:.3}")).unwrap_or_default()
}

pub fn export(runs: &[Run], size: (u32, u32), system: &str) -> (String, String) {
    let mut csv = String::from(
        "round,profile,mode,status,width,height,route,start_texture,restart_ms,forward_ms,backward_ms,forward_again_ms,seek_ms,max_error_ms,cpu_total_s,peak_working_set_mib,play_s,play_cpu_pct,vo_drop,decoder_drop\n",
    );
    let mut md = format!(
        "# zPlayer Benchmark · {} · {} × {}\n\n{system}\n\n",
        env!("CARGO_PKG_VERSION"),
        size.0,
        size.1
    );
    md.push_str("| 配置 | 测试 | 采样路径 | 轮数 | 重启 ms | 定位 ms | 最大偏差 ms | CPU 时间 s | 工作集峰值 MiB | 播放 CPU % | 输出 / 解码丢帧合计 |\n|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    let mut groups = BTreeMap::<_, Vec<&Measurement>>::new();
    let mut notes = String::new();
    for r in runs {
        let mode = if r.play { "play" } else { "seek" };
        let status = match &r.result {
            Ok(m) => m.status(),
            Err(message) => message,
        };
        if status != "ok" {
            writeln!(
                notes,
                "- 第 {} 轮 · {} · {mode} · {status}",
                r.round, r.profile
            )
            .unwrap();
        }
        write!(
            csv,
            "{},{},{mode},{status},{},{}",
            r.round, r.profile, size.0, size.1
        )
        .unwrap();
        if let Ok(m) = &r.result {
            groups
                .entry((r.profile, mode, m.route.name()))
                .or_default()
                .push(m);
            write!(csv, ",{},{}", m.route.name(), m.texture).unwrap();
            for v in [
                Some(m.restart),
                m.seek.map(|v| v[0]),
                m.seek.map(|v| v[1]),
                m.seek.map(|v| v[2]),
                m.seek_ms(),
                m.max_error,
                m.cpu_s,
                m.peak,
                m.play_s,
                m.play_cpu,
                m.vo_drop,
                m.decoder_drop,
            ] {
                write!(csv, ",{}", number(v)).unwrap();
            }
        } else {
            csv.push_str(&",".repeat(14));
        }
        csv.push('\n');
    }
    for ((profile, mode, route), rows) in groups {
        let values = |f: fn(&Measurement) -> Option<f64>| {
            rows.iter().map(|m| f(m)).collect::<Option<Vec<_>>>()
        };
        let show = |n: Option<f64>| n.map(|x| format!("{x:.3}")).unwrap_or_else(|| "—".into());
        let mid = |f| show(values(f).and_then(|v| median(&v)));
        let sum = |f| {
            values(f)
                .map(|v| v.iter().sum::<f64>().to_string())
                .unwrap_or_else(|| "—".into())
        };
        let max = values(|m| m.max_error).and_then(|v| v.into_iter().reduce(f64::max));
        writeln!(
            md,
            "| {profile} | {mode} | {route} | {} | {} | {} | {} | {} | {} | {} | {} / {} |",
            rows.len(),
            mid(|m| Some(m.restart)),
            mid(Measurement::seek_ms),
            show(max),
            mid(|m| m.cpu_s),
            mid(|m| m.peak),
            mid(|m| m.play_cpu),
            sum(|m| m.vo_drop),
            sum(|m| m.decoder_drop)
        )
        .unwrap();
    }
    md.push_str("\n重启计至 mpv 播放重启事件，与屏幕可见首帧分开。定位取每轮三次的中位数后再跨轮取中位数，其余时间、CPU 和工作集也按轮取中位数。总 CPU 时间和工作集峰值含启动，播放 CPU 为播放期间占全机比例。工作集不代表显存。\n\nnative 表示采样时观察到原生表面，direct-request 仅表示请求直接采样，software 表示软件解码，changed 表示路径有变化。缺项用 — 表示。仅汇总可解析的轮次，偏差或丢帧仍计入。详见 runs.csv。\n");
    if !notes.is_empty() {
        md.push_str("\n## 需检查的轮次\n\n");
        md.push_str(&notes)
    }
    (md, csv)
}
