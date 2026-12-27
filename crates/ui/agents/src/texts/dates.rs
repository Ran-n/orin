/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:03.933314
+ Revised: 	2026/12/27 04:04:03.933314
*/

//! Days, months and the clock, as `formats.rs` puts them together.

orin_i18n::texts! {
    today { "Today", "Hoxe" }
    yesterday { "Yesterday", "Onte" }
    just_now { "Just now", "Agora mesmo" }
    minutes_ago(minutes) { "{minutes} min ago", "Hai {minutes} min" }
    hours_ago(hours) { "{hours} h ago", "Hai {hours} h" }
    /// The time of day, as `strftime` takes it.
    clock { "%-I:%M %p", "%-H:%M" }
    monday { "Mon", "lun" }
    tuesday { "Tue", "mar" }
    wednesday { "Wed", "mér" }
    thursday { "Thu", "xov" }
    friday { "Fri", "ven" }
    saturday { "Sat", "sáb" }
    sunday { "Sun", "dom" }
    january { "Jan", "xan" }
    february { "Feb", "feb" }
    march { "Mar", "mar" }
    april { "Apr", "abr" }
    may { "May", "maio" }
    june { "Jun", "xuño" }
    july { "Jul", "xullo" }
    august { "Aug", "ago" }
    september { "Sep", "set" }
    october { "Oct", "out" }
    november { "Nov", "nov" }
    december { "Dec", "dec" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}
