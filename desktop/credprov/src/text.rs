// SPDX-License-Identifier: GPL-3.0-or-later
//! What the lock screen tile says, in the languages Duoverse speaks. LogonUI
//! can't read the app's translation files, so the few strings live here.

/// One of the tile's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text {
    /// The tile's title.
    Title,
    /// Under the title, before anything happens.
    Hint,
    /// The button.
    Unlock,
    /// The phone's owner said no, or didn't answer in time.
    Declined,
    /// This user isn't set up (or must set it up again).
    NotEnrolled,
    /// The phone isn't connected.
    PhoneAway,
    /// Too many failed tries.
    LockedOut,
    /// Duoverse isn't running in this session.
    NotRunning,
    /// Windows refused the password it got.
    Rejected,
    /// Anything else.
    Failed,
    /// Nobody has typed the password since a restart (or since Duoverse started).
    PasswordFirst,
    /// Duoverse stayed busy with another request.
    Busy,
    /// Duoverse runs as another account than the one signed in.
    OtherAccount,
    /// Something other than the installed Duoverse answered.
    OtherProgram,
}

/// The language to show: the primary language ID Windows reports.
pub fn get(text: Text, primary_language: u16) -> &'static str {
    let i = text as usize;
    let table: &[&str; 14] = match primary_language {
        0x07 => &DE,
        0x0a => &ES,
        0x11 => &JA,
        0x15 => &PL,
        0x16 => &PT,
        0x19 => &RU,
        0x1f => &TR,
        0x2a => &VI,
        0x04 => &ZH,
        _ => &EN,
    };
    table[i]
}

const EN: [&str; 14] = [
    "Unlock with phone",
    "Confirm with your fingerprint on your phone.",
    "Unlock",
    "Not confirmed on the phone.",
    "This account isn't set up to unlock with a phone. Turn it on in Duoverse on this PC.",
    "Your phone isn't connected. Bring it close, on the same network.",
    "Too many tries. Use your password, or try again later.",
    "Duoverse isn't running for this account.",
    "Windows didn't accept the password. If you changed it, set up unlocking again in Duoverse.",
    "Couldn't unlock with the phone. Use your password.",
    "After a restart, use your password once. Then you can unlock with your phone.",
    "Duoverse is busy with another request. Try again in a moment.",
    "Duoverse is running under another account. Start it normally, not as administrator, and try again.",
    "Something other than the installed Duoverse answered. Use your password, then restart Duoverse.",
];
const DE: [&str; 14] = [
    "Mit Telefon entsperren",
    "Bestätige mit deinem Fingerabdruck am Telefon.",
    "Entsperren",
    "Am Telefon nicht bestätigt.",
    "Dieses Konto ist nicht zum Entsperren mit dem Telefon eingerichtet. Schalte es in Duoverse auf diesem PC ein.",
    "Dein Telefon ist nicht verbunden. Bring es in die Nähe, im selben Netzwerk.",
    "Zu viele Versuche. Nutze dein Kennwort oder versuche es später.",
    "Duoverse läuft für dieses Konto nicht.",
    "Windows hat das Kennwort nicht angenommen. Wenn du es geändert hast, richte das Entsperren in Duoverse neu ein.",
    "Entsperren mit dem Telefon hat nicht geklappt. Nutze dein Kennwort.",
    "Nach einem Neustart einmal das Kennwort nutzen. Danach geht das Entsperren mit dem Telefon.",
    "Duoverse ist gerade mit einer anderen Anfrage beschäftigt. Versuche es gleich noch einmal.",
    "Duoverse läuft unter einem anderen Konto. Starte es normal, nicht als Administrator, und versuche es noch einmal.",
    "Statt des installierten Duoverse hat etwas anderes geantwortet. Nutze dein Kennwort und starte Duoverse dann neu.",
];
const ES: [&str; 14] = [
    "Desbloquear con el teléfono",
    "Confirma con tu huella en el teléfono.",
    "Desbloquear",
    "No se confirmó en el teléfono.",
    "Esta cuenta no está configurada para desbloquearse con el teléfono. Actívalo en Duoverse en este PC.",
    "Tu teléfono no está conectado. Acércalo, en la misma red.",
    "Demasiados intentos. Usa tu contraseña o inténtalo más tarde.",
    "Duoverse no se está ejecutando para esta cuenta.",
    "Windows no aceptó la contraseña. Si la cambiaste, vuelve a configurar el desbloqueo en Duoverse.",
    "No se pudo desbloquear con el teléfono. Usa tu contraseña.",
    "Tras reiniciar, usa tu contraseña una vez. Después podrás desbloquear con el teléfono.",
    "Duoverse está ocupado con otra solicitud. Inténtalo de nuevo en un momento.",
    "Duoverse se está ejecutando con otra cuenta. Ábrelo de forma normal, no como administrador, y vuelve a intentarlo.",
    "Respondió algo distinto del Duoverse instalado. Usa tu contraseña y después reinicia Duoverse.",
];
const JA: [&str; 14] = [
    "スマートフォンでロック解除",
    "スマートフォンで指紋を使って確認してください。",
    "ロック解除",
    "スマートフォンで確認されませんでした。",
    "このアカウントはスマートフォンでのロック解除が設定されていません。この PC の Duoverse でオンにしてください。",
    "スマートフォンが接続されていません。同じネットワークで近くに置いてください。",
    "試行回数が多すぎます。パスワードを使うか、後でもう一度お試しください。",
    "このアカウントで Duoverse が実行されていません。",
    "Windows がパスワードを受け付けませんでした。変更した場合は Duoverse でロック解除を設定し直してください。",
    "スマートフォンでロック解除できませんでした。パスワードを使ってください。",
    "再起動後は一度パスワードを使ってください。その後はスマートフォンでロック解除できます。",
    "Duoverse は別の要求を処理中です。少ししてからもう一度お試しください。",
    "Duoverse が別のアカウントで実行されています。管理者としてではなく通常どおり起動して、もう一度お試しください。",
    "インストールされている Duoverse 以外のものが応答しました。パスワードを使ってから、Duoverse を再起動してください。",
];
const PL: [&str; 14] = [
    "Odblokuj telefonem",
    "Potwierdź odciskiem palca na telefonie.",
    "Odblokuj",
    "Nie potwierdzono na telefonie.",
    "To konto nie ma włączonego odblokowywania telefonem. Włącz je w Duoverse na tym komputerze.",
    "Telefon nie jest połączony. Przybliż go, w tej samej sieci.",
    "Zbyt wiele prób. Użyj hasła albo spróbuj później.",
    "Duoverse nie działa dla tego konta.",
    "Windows nie przyjął hasła. Jeśli je zmieniłeś, skonfiguruj odblokowywanie w Duoverse od nowa.",
    "Nie udało się odblokować telefonem. Użyj hasła.",
    "Po ponownym uruchomieniu użyj raz hasła. Potem odblokujesz telefonem.",
    "Duoverse obsługuje teraz inne żądanie. Spróbuj ponownie za chwilę.",
    "Duoverse działa na innym koncie. Uruchom go normalnie, nie jako administrator, i spróbuj ponownie.",
    "Odpowiedział inny program niż zainstalowany Duoverse. Użyj hasła, a potem uruchom Duoverse ponownie.",
];
const PT: [&str; 14] = [
    "Desbloquear com o celular",
    "Confirme com sua digital no celular.",
    "Desbloquear",
    "Não confirmado no celular.",
    "Esta conta não está configurada para desbloquear com o celular. Ative no Duoverse deste PC.",
    "Seu celular não está conectado. Deixe-o perto, na mesma rede.",
    "Tentativas demais. Use sua senha ou tente mais tarde.",
    "O Duoverse não está em execução para esta conta.",
    "O Windows não aceitou a senha. Se você a mudou, configure o desbloqueio de novo no Duoverse.",
    "Não foi possível desbloquear com o celular. Use sua senha.",
    "Depois de reiniciar, use sua senha uma vez. Depois disso, dá para desbloquear com o celular.",
    "O Duoverse está ocupado com outro pedido. Tente de novo em instantes.",
    "O Duoverse está em execução em outra conta. Abra-o normalmente, não como administrador, e tente de novo.",
    "Algo diferente do Duoverse instalado respondeu. Use sua senha e depois reinicie o Duoverse.",
];
const RU: [&str; 14] = [
    "Разблокировать телефоном",
    "Подтвердите отпечатком пальца на телефоне.",
    "Разблокировать",
    "Не подтверждено на телефоне.",
    "Для этой учётной записи не настроена разблокировка телефоном. Включите её в Duoverse на этом ПК.",
    "Телефон не подключён. Поднесите его ближе, в той же сети.",
    "Слишком много попыток. Используйте пароль или попробуйте позже.",
    "Duoverse не запущен для этой учётной записи.",
    "Windows не принял пароль. Если вы его меняли, настройте разблокировку в Duoverse заново.",
    "Не удалось разблокировать телефоном. Используйте пароль.",
    "После перезагрузки один раз войдите с паролем. Потом можно будет разблокировать телефоном.",
    "Duoverse занят другим запросом. Попробуйте ещё раз чуть позже.",
    "Duoverse запущен под другой учётной записью. Запустите его как обычно, не от имени администратора, и попробуйте снова.",
    "Ответил не установленный Duoverse, а другая программа. Используйте пароль, затем перезапустите Duoverse.",
];
const TR: [&str; 14] = [
    "Telefonla kilidi aç",
    "Telefonunda parmak izinle onayla.",
    "Kilidi aç",
    "Telefonda onaylanmadı.",
    "Bu hesap telefonla kilit açmaya ayarlı değil. Bu bilgisayardaki Duoverse'te aç.",
    "Telefonun bağlı değil. Aynı ağda yakına getir.",
    "Çok fazla deneme. Parolanı kullan ya da daha sonra dene.",
    "Duoverse bu hesap için çalışmıyor.",
    "Windows parolayı kabul etmedi. Değiştirdiysen Duoverse'te kilit açmayı yeniden ayarla.",
    "Telefonla kilit açılamadı. Parolanı kullan.",
    "Yeniden başlattıktan sonra bir kez parolanı kullan. Sonra telefonla kilidi açabilirsin.",
    "Duoverse başka bir istekle meşgul. Birazdan yeniden dene.",
    "Duoverse başka bir hesapla çalışıyor. Yönetici olarak değil, normal şekilde başlat ve yeniden dene.",
    "Yüklü Duoverse yerine başka bir şey yanıt verdi. Parolanı kullan, sonra Duoverse'i yeniden başlat.",
];
const VI: [&str; 14] = [
    "Mở khóa bằng điện thoại",
    "Xác nhận bằng vân tay trên điện thoại.",
    "Mở khóa",
    "Chưa được xác nhận trên điện thoại.",
    "Tài khoản này chưa được thiết lập để mở khóa bằng điện thoại. Bật trong Duoverse trên PC này.",
    "Điện thoại chưa kết nối. Để gần, cùng mạng.",
    "Thử quá nhiều lần. Dùng mật khẩu hoặc thử lại sau.",
    "Duoverse không chạy cho tài khoản này.",
    "Windows không chấp nhận mật khẩu. Nếu bạn đã đổi, hãy thiết lập lại mở khóa trong Duoverse.",
    "Không mở khóa được bằng điện thoại. Hãy dùng mật khẩu.",
    "Sau khi khởi động lại, hãy dùng mật khẩu một lần. Sau đó bạn có thể mở khóa bằng điện thoại.",
    "Duoverse đang bận xử lý yêu cầu khác. Hãy thử lại sau giây lát.",
    "Duoverse đang chạy dưới tài khoản khác. Hãy mở bình thường, không chạy với quyền quản trị, rồi thử lại.",
    "Một chương trình khác, không phải Duoverse đã cài, đã phản hồi. Hãy dùng mật khẩu, rồi khởi động lại Duoverse.",
];
const ZH: [&str; 14] = [
    "用手机解锁",
    "请在手机上用指纹确认。",
    "解锁",
    "手机上未确认。",
    "此账户未设置用手机解锁。请在这台电脑的 Duoverse 中打开。",
    "手机未连接。请靠近并连接同一网络。",
    "尝试次数过多。请使用密码，或稍后再试。",
    "Duoverse 未在此账户下运行。",
    "Windows 未接受该密码。如果你改过密码，请在 Duoverse 中重新设置解锁。",
    "无法用手机解锁。请使用密码。",
    "重启后请先用密码登录一次，之后即可用手机解锁。",
    "Duoverse 正在处理另一个请求。请稍后再试。",
    "Duoverse 正以其他账户运行。请正常启动它，不要以管理员身份运行，然后重试。",
    "响应的不是已安装的 Duoverse。请使用密码，然后重新启动 Duoverse。",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_text_and_unknown_ones_get_english() {
        for table in [&EN, &DE, &ES, &JA, &PL, &PT, &RU, &TR, &VI, &ZH] {
            assert!(table.iter().all(|s| !s.is_empty() && !s.contains('\u{2014}')));
        }
        assert_eq!(get(Text::Unlock, 0x09), "Unlock");
        assert_eq!(get(Text::Unlock, 0x7f), "Unlock");
        assert_eq!(get(Text::Unlock, 0x07), "Entsperren");
        // The last text is in every table, at its place.
        assert_eq!(get(Text::OtherProgram, 0x09), EN[13]);
        assert_eq!(Text::OtherProgram as usize, EN.len() - 1);
    }
}
