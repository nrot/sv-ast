use lady_deirdre::lexis::Token;

#[derive(Token, Clone, Copy, PartialEq, Eq, Debug)]
#[define(BIN = '0' | '1')]
#[define(DEC = ['0'..'9'])]
#[define(HEX = DEC | ['A'..'F'] |['a'..'f'])]
#[define(HEXIM = HEX | 'z' | 'x' )]
#[define(BINIM = BIN | 'z' | 'x' )]
#[define(ALPHA = 'A'..'Z' | 'a'..'z')]
#[define(POSITIVE = ['1'..'9'] DEC*)]
#[define(ESCAPE = '\\' (
    | ['"', '\\', '/', 'b', 'f', 'n', 'r', 't']
    | ('u' HEX HEX HEX HEX)
))]
#[lookback(3)]
#[repr(u8)]
pub enum VerilogToken {
    EOI = 0,

    Mismatch = 1,

    #[rule("module")]
    #[priority(1)]
    Module,
    #[rule("endmodule")]
    #[priority(1)]
    EndModule,
    #[rule('{')]
    BraceOpen,
    #[rule('}')]
    BraceClose,
    #[rule("begin")]
    #[priority(1)]
    Begin,
    #[rule("end")]
    #[priority(1)]
    End,
    #[rule('(')]
    ArgOpen,
    #[rule(')')]
    ArgClose,
    #[rule('[')]
    BracketOpen,
    #[rule(']')]
    BracketClose,
    #[rule('#')]
    Parameters,
    #[rule("input")]
    #[priority(1)]
    Input,
    #[rule("output")]
    #[priority(1)]
    Output,
    #[rule("wire")]
    #[priority(1)]
    Wire,
    #[rule("reg")]
    #[priority(1)]
    Register,
    #[rule((DEC|'_')+ )]
    #[priority(2)]
    Number,
    #[rule('-'? DEC* '\''? 's'? ('B' | 'b') (BINIM|'_')+ )]
    #[priority(1)]
    BinNumber,
    #[rule('-'? DEC* '\''? 's'? ('D'|'d')? (DEC|'_')+ )]
    #[priority(1)]
    DecNumber,
    #[rule('-'? DEC* '\''? 's'? ('H' | 'h') (HEXIM|'_')+ )]
    #[priority(1)]
    HexNumber,
    #[rule("always")]
    #[priority(1)]
    Always,
    #[rule('@')]
    Dog,

    #[rule('"' (ESCAPE | ^['"', '\\'])* '"')]
    String,

    #[rule(ALPHA (ALPHA | DEC | '_' | '$' )* )]
    Literal,
    #[rule('\n' '\r'?)]
    #[priority(1)]
    NewLine,
    #[rule([' ', '\n', '\t', '\x0c', '\r']+)]
    Whitespace,
    #[rule('`')]
    GraveAccent,
    #[rule("`define")]
    MDefine,
    #[rule("assign")]
    #[priority(1)]
    Assign,
    #[rule("posedge")]
    #[priority(1)]
    Posedge,
    #[rule("negedge")]
    #[priority(1)]
    Negedge,
    #[rule('=')]
    Eq,
    #[rule(';')]
    SemiColon,
    #[rule('&')]
    And,
    #[rule('|')]
    Or,
    #[rule(':')]
    Colon,
    #[rule(',')]
    Comma,
}
