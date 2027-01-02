use super::*;

fn names(ending: &str, text: &str) -> Vec<String> {
    let found = declared_in(language_of(ending).unwrap(), text);
    found.into_iter().map(|d| d.name).collect()
}

#[test]
fn each_language_is_read_its_own_way() {
    for (ending, text, want) in [
        (
            "rs",
            "pub(crate) async fn run<T>(x: T) {\n    let fn_like = 1;\nstruct Bed;\npub const MOST: u8 = 1;\nmacro_rules! say {\nimpl Bed {\n    fn sleep(&self)",
            &["run", "Bed", "MOST", "say", "sleep"][..],
        ),
        (
            "ts",
            "export default class Shop {\n  async buy(what: string): Promise<void> {\n    if (x) {\n    for (const a of b) {\n  }\nexport const add = (a: number) => a;\nconst helper = async () => {\nexport const LIMIT = 3;\nconst local = 3;\ninterface Item {",
            &["Shop", "buy", "add", "helper", "LIMIT", "Item"],
        ),
        (
            "py",
            "class A:\n    def f(self):\nasync def g():\nx = def_()",
            &["A", "f", "g"],
        ),
        (
            "go",
            "func (s *Server) Run() error {\nfunc main() {\ntype Server struct {\n\tvar x = 1",
            &["Run", "main", "Server"],
        ),
        (
            "java",
            "public final class Till {\n    private static int sum(List<Integer> all) {\n    return add(x);\n    @Override public String toString() {\npublic interface Coin {",
            &["Till", "sum", "toString", "Coin"],
        ),
        (
            "cs",
            "internal sealed record Money(int Cents);\n    public async Task<int> PayAsync(Money m)\n    {",
            &["Money", "PayAsync"],
        ),
        (
            "kt",
            "data class User(val n: String)\nsuspend fun load(id: Int): User {\nobject Repo {",
            &["User", "load", "Repo"],
        ),
        (
            "cpp",
            "class Lamp : public Base {\nint Lamp::light(int x) {\n  return x;\n  foo(x);\n#define BIG 3\nstruct fwd;",
            &["Lamp", "Lamp::light", "BIG"],
        ),
        (
            "php",
            "abstract class Cart {\n    public static function of(array $x): self {",
            &["Cart", "of"],
        ),
        (
            "rb",
            "module Shop\n  class Cart\n    def self.empty?\n",
            &["Shop", "Cart", "empty?"],
        ),
        (
            "ex",
            "defmodule Shop.Cart do\n  def add(a) do\n  defp sum(x), do: x",
            &["Shop.Cart", "add", "sum"],
        ),
        (
            "sql",
            "CREATE TABLE IF NOT EXISTS orders (\ncreate unique index by_day on orders",
            &["orders", "by_day"],
        ),
        ("ps1", "function Get-Thing($x) {", &["Get-Thing"]),
        (
            "sh",
            "say_hi() {\nfunction bye() {\necho x",
            &["say_hi", "bye"],
        ),
    ] {
        assert_eq!(names(ending, text), want, "{ending}");
    }
    assert_eq!(language_of("TSX"), language_of("ts"));
    assert_eq!(language_of("png"), None);
}

#[test]
fn a_declaration_says_where_it_stands_and_how_it_reads() {
    let text = "// fn not_this()\n\npub fn open(path: &Path) -> io::Result<File> {\n";
    let found = declared_in(language_of("rs").unwrap(), text);
    let want = Declaration {
        name: "open".into(),
        line: 3,
        text: "pub fn open(path: &Path) -> io::Result<File>".into(),
    };
    assert_eq!(found, [want]);
    // A file that a program wrote is one long line.
    let packed = format!("function a(){{{}}}", "x;".repeat(900));
    assert!(names("js", &packed).is_empty());
}
