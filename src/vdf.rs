//! A minimal parser for Valve's text-based KeyValues format (".vdf" files), which Steam uses for
//! files like "libraryfolders.vdf" and "loginusers.vdf". (On Linux, it is also used for
//! "registry.vdf", which has the data that is stored in the registry on Windows.)
//!
//! Only the subset of the format that Steam actually writes is supported: quoted (or bare) keys,
//! quoted (or bare) string values, nested objects in braces, and "//" comments. Conditionals like
//! "[$WIN32]" are skipped.

#[derive(Debug, PartialEq)]
pub enum Vdf {
    Str(String),
    Obj(Vec<(String, Vdf)>),
}

impl Vdf {
    /// Looks up a direct child by key. Keys are matched case-insensitively, since Steam is not
    /// consistent about casing (e.g. "Valve" vs "valve").
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Obj(entries) => entries
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v),
            Vdf::Str(_) => None,
        }
    }

    /// Follows a path of keys from this node.
    #[cfg(any(test, not(windows)))]
    pub fn get_path(&self, keys: &[&str]) -> Option<&Vdf> {
        keys.iter().try_fold(self, |node, key| node.get(key))
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Vdf::Str(s) => Some(s),
            Vdf::Obj(_) => None,
        }
    }

    pub fn entries(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Obj(entries) => entries,
            Vdf::Str(_) => &[],
        }
    }
}

#[derive(Debug, PartialEq)]
enum Token {
    Str(String),
    Open,
    Close,
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&c) = chars.peek() {
        match c {
            c if c.is_whitespace() => {
                chars.next();
            }
            '{' => {
                chars.next();
                tokens.push(Token::Open);
            }
            '}' => {
                chars.next();
                tokens.push(Token::Close);
            }
            '/' => {
                // Comment until the end of the line.
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '[' => {
                // Conditional, e.g. "[$WIN32]"; ignore it.
                for c in chars.by_ref() {
                    if c == ']' {
                        break;
                    }
                }
            }
            '"' => {
                chars.next();
                let mut s = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some(other) => s.push(other),
                            None => break,
                        },
                        other => s.push(other),
                    }
                }
                tokens.push(Token::Str(s));
            }
            _ => {
                let mut s = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_whitespace() || c == '{' || c == '}' || c == '"' {
                        break;
                    }
                    s.push(c);
                    chars.next();
                }
                tokens.push(Token::Str(s));
            }
        }
    }

    tokens
}

fn parse_object(tokens: &mut std::iter::Peekable<std::vec::IntoIter<Token>>) -> Vdf {
    let mut entries = Vec::new();

    while let Some(token) = tokens.next() {
        let key = match token {
            Token::Str(key) => key,
            Token::Close => break,
            Token::Open => continue, // Malformed; skip it.
        };

        match tokens.next() {
            Some(Token::Str(value)) => entries.push((key, Vdf::Str(value))),
            Some(Token::Open) => entries.push((key, parse_object(tokens))),
            Some(Token::Close) | None => break,
        }
    }

    Vdf::Obj(entries)
}

/// Parses a VDF document. The result is always an object containing the top-level entries.
/// Malformed input is parsed on a best-effort basis rather than rejected.
pub fn parse(input: &str) -> Vdf {
    let mut tokens = tokenize(input).into_iter().peekable();
    parse_object(&mut tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_registry() {
        let input = r#"
"Registry"
{
	"HKCU"
	{
		"Software"
		{
			"Valve"
			{
				"Steam"
				{
					"SourceModInstallPath"		"C:\\Program Files (x86)\\Steam\\steamapps\\sourcemods"
					"ActiveProcess"
					{
						"pid"		"1234"
						"ActiveUser"		"12345678"
					}
				}
			}
		}
	}
}
"#;
        let vdf = parse(input);
        let active_user = vdf
            .get_path(&[
                "Registry",
                "HKCU",
                "Software",
                "valve",
                "steam",
                "ActiveProcess",
                "ActiveUser",
            ])
            .and_then(Vdf::as_str);
        assert_eq!(active_user, Some("12345678"));

        let mod_path = vdf
            .get_path(&[
                "Registry",
                "HKCU",
                "Software",
                "Valve",
                "Steam",
                "SourceModInstallPath",
            ])
            .and_then(Vdf::as_str);
        assert_eq!(
            mod_path,
            Some("C:\\Program Files (x86)\\Steam\\steamapps\\sourcemods")
        );
    }

    #[test]
    fn handles_comments_conditionals_and_bare_tokens() {
        let input = "// comment\nroot { key value [$LINUX] other \"quoted value\" }";
        let vdf = parse(input);
        assert_eq!(
            vdf.get_path(&["root", "key"]).and_then(Vdf::as_str),
            Some("value")
        );
        assert_eq!(
            vdf.get_path(&["root", "other"]).and_then(Vdf::as_str),
            Some("quoted value")
        );
    }

    #[test]
    fn tolerates_truncated_input() {
        let vdf = parse("\"a\" { \"b\" { \"c\" \"d\"");
        assert_eq!(
            vdf.get_path(&["a", "b", "c"]).and_then(Vdf::as_str),
            Some("d")
        );
    }
}
