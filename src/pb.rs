use indicatif::{ProgressBar, ProgressStyle};

pub fn get_progress_bar(total_words: &u64) -> ProgressBar {
    let pb = ProgressBar::new(*total_words);

    pb.set_style(
        ProgressStyle::with_template(
            "{msg:20} {pos:>6}/{len:<6} words \
         {per_sec:>16} {eta_precise} [{wide_bar}] {percent:>3}%",
        )
        .unwrap()
        .progress_chars("##-")
        .with_key(
            "per_sec",
            |state: &indicatif::ProgressState, w: &mut dyn std::fmt::Write| {
                let _ = write!(w, "{:.1} words/s", state.per_sec());
            },
        ),
    );

    pb
}
