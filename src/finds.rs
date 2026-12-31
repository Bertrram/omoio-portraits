//! The trinkets and Legendary Treasures of a copy of a game, written as
//! `trinkets.json` and `treasures.json` with a picture of each beside them,
//! `trinkets/<id>.png` and `treasures/<id>.png`. The README says what is in
//! the files.

use crate::hats::Bonus;
use crate::output::Output;
use crate::upgrades::quoted;

/// The format of both files. A change an older reader of them would get
/// wrong gives them the next number.
const VERSION: u32 = 1;
pub const TRINKETS: &str = "trinkets";
pub const TREASURES: &str = "treasures";

/// A trinket or treasure as the files have it. All but the number and the
/// name may be left out.
#[derive(Default, Debug, PartialEq)]
pub struct Find {
    pub id: u32,
    pub name: String,
    /// The level it is in, by the game's own name for it.
    pub level: Option<String>,
    /// The game's own sentence on where it is found.
    pub place: Option<String>,
    pub adds: Vec<Bonus>,
    /// What it costs, and the Portal Master rank it takes, for what is sold.
    pub price: Option<u32>,
    pub rank: Option<u32>,
}

impl Find {
    fn line(&self) -> String {
        let mut line = format!("{{\"id\":{},\"name\":{}", self.id, quoted(&self.name));
        for (field, text) in [("level", &self.level), ("where", &self.place)] {
            if let Some(text) = text {
                line += &format!(",\"{field}\":{}", quoted(text));
            }
        }
        if !self.adds.is_empty() {
            let adds: Vec<String> = self.adds.iter().map(|(stat, amount)| format!("{{\"stat\":\"{stat}\",\"amount\":{amount}}}")).collect();
            line += &format!(",\"adds\":[{}]", adds.join(","));
        }
        for (field, number) in [("price", self.price), ("rank", self.rank)] {
            if let Some(number) = number {
                line += &format!(",\"{field}\":{number}");
            }
        }
        line + "}"
    }
}

/// Writes the list as `<kind>.json`, `kind` being `TRINKETS` or `TREASURES`.
/// The pictures go through `hat_pictures::write_into` with the same `kind`.
pub fn write_list(out: &Output, kind: &str, language: &str, finds: &[Find]) -> Result<(), String> {
    let lines: Vec<String> = finds.iter().map(Find::line).collect();
    let list = format!("{{\"version\":{VERSION},\"language\":{},\"{kind}\":[\n{}\n]}}\n", quoted(language), lines.join(",\n"));
    std::fs::write(out.folder().join(format!("{kind}.json")), list).map_err(|_| format!("Couldn't write the {kind} into the folder."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrades::tests::temporary;

    #[test]
    fn a_list_has_only_what_is_known() {
        let folder = temporary("finds-list");
        std::fs::create_dir_all(&folder).unwrap();
        let bare = Find { id: 0, name: "A \"thing\"".into(), ..Find::default() };
        let full = Find { id: 314, name: "B".into(), level: Some("L".into()), place: Some("W".into()), adds: vec![("luck", 15)], price: Some(900), rank: Some(37) };
        write_list(&Output::new(&folder), TREASURES, "en", &[bare, full]).unwrap();
        assert_eq!(
            std::fs::read_to_string(folder.join("treasures.json")).unwrap(),
            r#"{"version":1,"language":"en","treasures":[
{"id":0,"name":"A \"thing\""},
{"id":314,"name":"B","level":"L","where":"W","adds":[{"stat":"luck","amount":15}],"price":900,"rank":37}
]}
"#
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
