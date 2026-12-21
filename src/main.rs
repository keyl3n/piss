use colored::Colorize;
use rand::Rng;
use rand::seq::IndexedRandom;
use serde_json::json;
use std::io::{self, Write};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

const GEMINI_MODEL_URL: &str =
    "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.5-flash-lite:generateContent";

const ANDY_ASCII: &str = "==========*********#####################%##%#
===--===+******++++++****###################%
----===+++=+++*=*=.:--:===-=+################
---===++==:=-=-=+-==+=====+=-=*##############
--==+==-::-::::=+**=====++==+==*#############
====-:::::::::==*#*==--=--=====***###########
===-::::::::--=+*#*+=-==-:-==-==+*###########
==+=-.:.:-===**####***#*+=+*+---=+*##########
=+++:.:-=-======++**###***#%#+--==*##########
+++=.:-==---=======***++++**#*=:=***#########
+++::.:=====+++==+:+%*:*=*%###+=+*###########
+++:=-*===-::-==**:=+=%---=***#**:*#*########
+++-:=++***#%%%%*:*%%%*%%*=*%%%*****##*######
==-:-==*+*#*****-*==**%+%%%%%%##=****###*####
:::-======++**+==::==.-****++**#***********##
:::=-=======+++===+++********###***#****#*#*#
:--===============**%%%#*+****#************##
--==-========---::-:---*+==+**#**************
=+**+-=======--:::::::..:=++**#**************
===+++-==============***+=+******************
===+++==============+*##**+******************
==+++++---=====++**#####*********************
@@+++++---=--==+***####**+*******************
@%+++++-=---=-======+++++********************
*+++++---===---========+*********************
::::=================+***********************";

fn working(text: &str, duration_ms: u64, keep: bool) {
    let total = Duration::from_millis(duration_ms);
    let start = Instant::now();
    let mut dots = 0;

    while start.elapsed() < total {
        print!("\r{}{:<3}", text, ".".repeat(dots));
        io::stdout().flush().unwrap();

        dots = (dots + 1) % 4;
        thread::sleep(Duration::from_millis(400));
    }

    if keep {
        // leave the finished line on screen with all three dots
        print!("\r{}...", text);
        io::stdout().flush().unwrap();
    } else {
        // clear the line
        print!("\r{}\r", " ".repeat(text.len() + 3));
        io::stdout().flush().unwrap();
    }
}

static GOOGLE_API_KEY: Mutex<String> = Mutex::new(String::new());

fn set_api_key(new_key: &str) {
    let mut key = GOOGLE_API_KEY.lock().unwrap();
    *key = new_key.to_string();
}

fn get_api_key() -> String {
    GOOGLE_API_KEY.lock().unwrap().clone()
}

fn generate_content(prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    let response = ureq::post(GEMINI_MODEL_URL)
        .header("X-goog-api-key", get_api_key())
        .send_json(json!({
            "contents": [{
                "parts": [{
                    "text": prompt
                }]
            }]
        }))?;

    Ok(response.into_body().read_to_string()?)
}

fn is_number(s: &str) -> bool {
    s.trim().parse::<f64>().is_ok()
}

fn yams(flags: Vec<String>) {
    let pink = flags.iter().any(|f| f == "--pink") || flags.iter().any(|f| f == "-p");
    let used_both_pink_flags =
        flags.iter().any(|f| f == "--pink") && flags.iter().any(|f| f == "-p");

    if pink {
        println!(
            "{} pink yams requested! goons may be immaculate",
            "warning:".yellow().bold()
        );
    }
    if used_both_pink_flags {
        println!(
            "{} -p and --pink are aliases; using both is unnecessary",
            "warning:".yellow().bold()
        );
    }

    println!("{} how many? ", "?".yellow().bold());

    io::stdout().flush().unwrap();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).unwrap() == 0 {
        return; // EOF (Ctrl+D)
    }
    let input = input.trim();
    thread::sleep(Duration::from_millis(500));
    if !is_number(input) {
        println!("{} that's not a number", "error:".red().bold())
    } else {
        if input.contains('.') {
            println!("{} bro u cant HaV HaF a yam.", "error:".red().bold())
        } else {
            let num: i64 = input.parse().unwrap();
            if num < 1 {
                println!("{} bad kitten", "error:".red().bold())
            } else if pink {
                println!(
                    "{}",
                    format!("ORDERED {} PINK YAMS. CONSUME IN MODERATION!!1", num)
                        .white()
                        .on_truecolor(255, 0, 255)
                );
            } else {
                println!(
                    "{} {} poor like kenny",
                    "error:".red().bold(),
                    "insufficient account balance:".bold()
                );
            }
        }
    }
}

fn verity(flags: Vec<String>) {
    let tsundere = flags.iter().any(|f| f == "--tsundere");
    io::stdout().flush().unwrap();

    if get_api_key().is_empty() {
        thread::sleep(Duration::from_millis(1500));
        println!(
            "{} {}",
            "Verity:".black().on_yellow().bold(),
            "Boi I need Keys Keys Keys!".yellow().bold()
        );
        thread::sleep(Duration::from_millis(1200));
        println!(
            "{} {}",
            "Verity:".black().on_yellow().bold(),
            "Go to https://aistudio.google.com/api-keys. Then Create one!"
                .yellow()
                .bold()
        );
        thread::sleep(Duration::from_millis(1200));
        println!(
            "{} {}",
            "Verity:".black().on_yellow().bold(),
            "Then just give me ✨ Le Key ✨. I Promise I won't hack it!"
                .yellow()
                .bold()
        );
        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            return;
        }
        let input = input.trim();
        set_api_key(input);
        println!(
            "{} {}",
            "Verity:".black().on_yellow().bold(),
            "Thank u for the key my o algo. Run Verity again!"
                .yellow()
                .bold()
        );
    } else {
        println!(
            "{} Hello, I'm Verity, your personal helper friend! Ask me anything! I know everything.",
            "?".yellow().bold()
        );
        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            return; // EOF (Ctrl+D)
        }
        let input = input.trim();

        println!("{}", "Processing...".yellow());

        let mut system_prompt = String::from(
            "Keep the response short, 1-3 sentences max. Talk like Verity from the viral Minecraft web series of the same name. Do not talk like a narrator please and thank you. If a question can be answered in 1 word like 'what is 2+2?' then just do one word, so in that case you'd just say 4.",
        );
        if tsundere {
            system_prompt.push_str(" Also act like a tsundere.")
        }
        system_prompt.push_str(" Additional note: SPECIFICALLY if the user asks about the capital of France, answer 'Oh oui oui oui, it is Paris! Mer ci!'");

        match generate_content(&format!(
            "System Prompt: {}\nUser Prompt: {}",
            system_prompt,
            input.trim()
        )) {
            Ok(body) => {
                let json: serde_json::Value = serde_json::from_str(&body).unwrap();

                let text = &json["candidates"][0]["content"]["parts"][0]["text"];

                println!(
                    "{} {}",
                    "Verity:".black().on_yellow().bold(),
                    text.as_str().unwrap_or("No response")
                );
            }
            Err(e) => {
                println!(
                    "{} {}",
                    "Verity:".black().on_yellow().bold(),
                    "Sorry i cannot fulfill this request".yellow().bold()
                );
                println!("{} {}", "Verity:".black().on_yellow().bold(), e);
            }
        }
    }

    //println!("{}", "That question fucking sucked. *turns evil* *kills*".black().on_red().bold());
}

fn robuxgen() {
    working("Loading app", 2000, true);
    println!();
    println!("{}", "\nRoGen REHANCED v1.04".bold());
    thread::sleep(Duration::from_millis(500));
    working("Checking for updates", 1000, true);
    print!(" none available\n");
    println!();
    print!("{} ", "Enter your Roblox username:".bold());
    io::stdout().flush().unwrap();
    let mut username = String::new();
    if io::stdin().read_line(&mut username).unwrap() == 0 {
        return; // EOF (Ctrl+D)
    }
    let username = username.trim();
    println!("Ok {}", username);
}

fn main() {
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    const GIT_HASH: &str = env!("GIT_HASH");
    const BUILD_TIME: &str = env!("BUILD_TIME");

    let mut gassiness = 0;

    // all gc members btw :joy:
    let fems = [
        "keylen",
        "bmc",
        "lilac",
        "foks",
        "i_haf",
        "joe",
        "laziestdonut",
        "plasma airjet",
        "val",
        "avara",
        "washy",
        "shade",
        "coolguy",
        "ambush",
    ];

    println!("Plasmixiryum Integrated Shell System 9: Israeli-mandated Edition");
    println!("Type 'help' for guidance from the all-new Plasma AI Assistant!");
    loop {
        print!("> ");

        // Flush stdout so the prompt appears before waiting for input
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break; // EOF (Ctrl+D)
        }

        if input.starts_with("cargo ") {
            println!("dumbass");
            continue;
        }

        // First word is the command, the rest are flags (e.g. "yams --pink")
        let line = input.trim().to_lowercase();
        let mut parts = line.split_whitespace();
        let cmd = parts.next().unwrap_or("");
        let flags: Vec<String> = parts.map(String::from).collect();

        let line_no_whitespace = line.replace(' ', "");
        if line_no_whitespace == "fem|yams" {
            let pick = fems.choose(&mut rand::rng()).unwrap();
            println!("attempting to acquire yams from {}...", pick.bold());
        } else {
            match cmd {
                "yams" => yams(flags),
                "verity" => verity(flags),
                "robuxgen" => robuxgen(),
                "killeveryone" => println!("fuckkkk everyone is dead fuckkk its so over"),
                "fem" => {
                    let pick = fems.choose(&mut rand::rng()).unwrap();
                    println!("{}", pick);
                }
                "andy" => println!("{}", ANDY_ASCII),
                "fortune" => {
                    let harm_in_days = rand::random_range(4..=122);
                    println!(
                        "Harm in {} days\nDeath in {} days",
                        harm_in_days,
                        harm_in_days + rand::random_range(1..=3)
                    );
                }
                "getgassier" => {
                    gassiness += 10;
                    println!(
                        "{} you are now at {}% gassiness.",
                        "gassy:".green().bold(),
                        gassiness
                    )
                }
                "fart" => {
                    if gassiness < 1 {
                        println!(
                            "{} you need to be holding gas in before opening yo bootyhole.",
                            "OOPSIE POOPSIE!".red().bold()
                        );
                    } else {
                        println!(
                            "{} you just farted {}% atmosphere's worth of gas!",
                            "BRAAAAP!".bold().green(),
                            gassiness
                        );
                        gassiness = 0;
                    }
                }
                "selfdestruct" => {
                    const CHARSET: &[u8] = b"abcdef0123456789";
                    let mut rng = rand::rng();

                    let file_qty = rand::random_range(33..=189);

                    for _ in 0..file_qty {
                        let file_id: String = (0..20)
                            .map(|_| {
                                let idx = rng.random_range(0..CHARSET.len());
                                CHARSET[idx] as char
                            })
                            .collect();
                        let deletion_time = rand::random_range(50..=1000);
                        print!("erasing sector with id {}...", file_id.bold());
                        io::stdout().flush().unwrap();
                        thread::sleep(Duration::from_millis(deletion_time));
                        println!(" {}", "done".green());
                        thread::sleep(Duration::from_millis(50));
                    }

                    print!("destroying master boot record...");
                    io::stdout().flush().unwrap();
                    thread::sleep(Duration::from_millis(rand::random_range(433..=689)));
                    println!(" {}", "done".green());

                    print!("shredding filesystem...");
                    io::stdout().flush().unwrap();
                    thread::sleep(Duration::from_millis(rand::random_range(4330..=6890)));
                    println!(" {}", "done".green());
                }
                "about" => println!(
                    "{}
- {}: developer, maintainer
- {}: developer
- {}: eponym

{}
- {}
fuck you
- {}
feminine
- {}
yes!

{}
commit: {} | version: v{} | built: {}",
                    "credits".bold().underline(),
                    "keylen".bold(),
                    "Bigmancozmo".bold(),
                    "Plasma AirJet".bold(),
                    "faq".bold().underline(),
                    "why is the app called PISS?".bold(),
                    "why did you name it after plasma airjet?".bold(),
                    "Does this have codes??".bold(),
                    "build info".bold().underline(),
                    GIT_HASH,
                    VERSION,
                    BUILD_TIME,
                ),
                "help" | "?" => println!(
                    "{}
{}

- {} {} order yams online
    {}
    -p, --pink           Orders pink yams

    {} pipe fem into yams with 'fem | yams' to get the yams of a random fem
- {} {} ask verity something
    {}
    --tsundere           Makes verity a tsundere
- {} {} Get FREE Robux in a few simple steps!
- {} DESTROY piss
- {} kill everyone
- {} {} generate a random fem
- {} view a photo of an evil boy with a brittle, black heart.
    {} you might want to enlarge your terminal for this one
- {} tell your fortune
- {} become incredibly gassy
- {} let all ur stinky gas out. u must have ran getgassier at least once before T.S.
- {} view this menu (alias: ?)
- {} quit the terminal session (aliases: quit, q)

for more information about piss, use the {} command",
                    "commands".underline().bold(),
                    "THIS IS NOT A FETISH APP EVERYTHING HERE IS A JOKE"
                        .bold()
                        .black()
                        .on_white(),
                    "[MOST POPULAR]".bold().yellow(),
                    "yams:".bold(),
                    "options".bold(),
                    "tip:".italic(),
                    "[✦ AI]".bold().blue(),
                    "verity:".bold(),
                    "options".bold(),
                    "[TRENDING]".bold().truecolor(255, 165, 0),
                    "robuxgen:".bold(),
                    "selfdestruct:".bold(),
                    "killeveryone:".bold(),
                    "[NSFW]".bold().truecolor(235, 115, 215),
                    "fem:".bold(),
                    "andy:".bold(),
                    "tip:".italic(),
                    "fortune:".bold(),
                    "getgassier:".bold(),
                    "fart:".bold(),
                    "help:".bold(),
                    "exit:".bold(),
                    "about".bold().underline(),
                ),
                "quit" | "exit" | "q" => {
                    println!("exited session");
                    break;
                }
                "" => println!("{} please enter a command", "error:".red().bold()),
                _ => println!("{} invalid command", "error:".red().bold()),
            }
        }
    }
}
