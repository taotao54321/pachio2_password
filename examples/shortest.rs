use pachio2_password::*;

fn main() {
    let mut chars = [PasswordChar::Space; 20];

    /*
    // 1 文字の有効なパスワードは存在しない。
    for ch in PasswordChar::iter() {
        chars[0] = ch;
        let password = Password::new(chars);
        if let Ok(_state) = load_from_password(&password) {
            println!("{password}");
        }
    }
    */

    for ch0 in PasswordChar::iter() {
        chars[0] = ch0;
        for ch1 in PasswordChar::iter() {
            chars[1] = ch1;
            let password = Password::new(chars);
            if let Ok(_state) = load_from_password(&password) {
                println!("{password}");
            }
        }
    }
}
