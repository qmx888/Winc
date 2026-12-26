//! 符号识别的用例：只测「文本 → 符号列表」的外部行为。

use super::*;
use ropey::Rope;
use winc_syntax::find;

fn symbols_in(language_id: &str, text: &str) -> Vec<(String, SymbolKind)> {
    let language = find(language_id).unwrap();
    let rope = Rope::from_str(text);
    symbols(&rope, language)
        .into_iter()
        .map(|symbol| (symbol.name, symbol.kind))
        .collect()
}

#[test]
fn just_recipes_are_functions_and_assignments_are_variables() {
    let text = "version := \"1.0\"\n\
                flags += \"--x\"\n\
                \n\
                build:\n\
                \t./build.sh\n\
                \n\
                deploy target env=\"dev\":\n\
                \tjust deploy-all\n";
    let items = symbols_in("justfile", text);
    assert_eq!(
        items,
        vec![
            ("version".to_owned(), SymbolKind::Variable),
            ("flags".to_owned(), SymbolKind::Variable),
            ("build".to_owned(), SymbolKind::Function),
            ("deploy".to_owned(), SymbolKind::Function),
        ]
    );
}

#[test]
fn just_silent_recipes_attributes_and_imports_are_handled() {
    let text = "@test:\n\
                \techo ok\n\
                \n\
                [private]\n\
                server:\n\
                \techo up\n\
                \n\
                import 'shared/flags.just'\n\
                mod build\n";
    let items = symbols_in("justfile", text);
    assert_eq!(
        items,
        vec![
            ("test".to_owned(), SymbolKind::Function),
            ("server".to_owned(), SymbolKind::Function),
            ("shared/flags.just".to_owned(), SymbolKind::Module),
            ("build".to_owned(), SymbolKind::Module),
        ]
    );
}
