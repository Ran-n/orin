/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.382177
+ Revised: 	2026/12/27 03:56:39.744152
*/

//! What stopped a request to a forge. Each is the end of a longer sentence, so none starts with a
//! capital or ends with a full stop. `kind` is the system's error in a word or two of English.

orin_i18n::texts! {
    timed_out { "the request timed out", "a petición esgotou o tempo de espera" }
    host_not_found { "the server couldn't be found", "non se atopou o servidor" }
    not_connected { "the connection failed", "fallou a conexión" }
    answer_too_large { "the answer was too large", "a resposta era grande de máis" }
    not_https { "the server didn't use HTTPS", "o servidor non usou HTTPS" }
    not_secure { "the secure connection failed", "fallou a conexión segura" }
    connection_broke(kind) { "the connection broke ({kind})", "cortouse a conexión ({kind})" }
    download_broke(kind) { "the download broke off ({kind})", "cortouse a descarga ({kind})" }
    failed { "the request failed", "fallou a petición" }
    took_too_long(minutes) {
        "the download took longer than {minutes} minutes",
        "a descarga tardou máis de {minutes} minutos"
    }
    proxy(variable) {
        "{variable} doesn't name a proxy Orin can use",
        "{variable} non indica un proxy que Orin poida usar"
    }
    stopped { "the check stopped unexpectedly", "a comprobación parou de súpeto" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}
