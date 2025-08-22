//export PATH="/opt/homebrew/Cellar/llvm/20.1.7/bin:$PATH"

use melior::{
    Context,
    dialect::{arith, func, DialectRegistry},
    ir::{
        *, 
        attribute::{StringAttribute, TypeAttribute}, 
        r#type::FunctionType,
    },
    utility::register_all_dialects,
};
use melior::ir::operation::OperationLike;
use std::iter::Peekable;

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Symbol(String),
    Number(i64),
    List(Vec<Expr>),
}

#[derive(Debug, Clone)]
struct Function {
    name: String,
    args: Vec<String>,
    body: Expr,
}

fn tokenize(s: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for c in s.chars() {
        match c {
            '(' | ')' => {
                if !current.is_empty() { tokens.push(current.clone()); current.clear(); }
                tokens.push(c.to_string());
            }
            ' ' | '\n' | '\t' => {
                if !current.is_empty() { tokens.push(current.clone()); current.clear(); }
            }
            _ => current.push(c),
        }
    }
    if !current.is_empty() { tokens.push(current); }
    tokens
}

fn parse_expr(tokens: &mut Peekable<impl Iterator<Item=String>>) -> Expr {
    if let Some(token) = tokens.next() {
        match token.as_str() {
            "(" => {
                let mut list = Vec::new();
                while tokens.peek().map(|t| t != ")").unwrap_or(false) {
                    list.push(parse_expr(tokens));
                }
                tokens.next(); // skip ')'
                Expr::List(list)
            }
            ")" => panic!("Unexpected ')'"),
            t => {
                if let Ok(n) = t.parse() { Expr::Number(n) }
                else { Expr::Symbol(t.to_string()) }
            }
        }
    } else { panic!("Unexpected EOF") }
}

// Parse top-level defun
fn parse_defun(code: &str) -> Function {
    let mut tokens = tokenize(code).into_iter().peekable();
    if let Expr::List(list) = parse_expr(&mut tokens) {
        if list[0] != Expr::Symbol("defun".to_string()) { panic!("Expected defun") }
        let name = if let Expr::Symbol(s) = &list[1] { s.clone() } else { panic!("Invalid name") };
        let args = if let Expr::List(arg_list) = &list[2] {
            arg_list.iter().map(|a| {
                if let Expr::Symbol(s) = a { s.clone() } else { panic!("Invalid arg") }
            }).collect()
        } else { panic!("Invalid args") };
        let body = list[3].clone();
        Function { name, args, body }
    } else { panic!("Expected list") }
}

// ----------------------
// Lower AST -> MLIR
// ----------------------
fn lower_function<'c>(context: &'c Context, func_ast: Function) -> Module<'c> {
    let location = Location::unknown(context);
    let module = Module::new(location);
    let index_type = Type::index(context);

    module.body().append_operation(func::func(
        context,
        StringAttribute::new(context, &func_ast.name),
        TypeAttribute::new(
            FunctionType::new(
                context,
                &vec![index_type; func_ast.args.len()],
                &[index_type]
            ).into()
        ),
        {
            let args_with_loc: Vec<(Type, _)> = func_ast.args.iter().map(|_| (index_type, location)).collect();
            let block = Block::new(&args_with_loc);

            if let Expr::List(items) = func_ast.body {
                if items.len() == 3 && items[0] == Expr::Symbol("+".to_string()) {
                    let a = block.argument(0).unwrap();
                    let b = block.argument(1).unwrap();
                    let sum = block.append_operation(arith::addi(a.into(), b.into(), location));
                    block.append_operation(func::r#return(&[sum.result(0).unwrap().into()], location));
                } else {
                    panic!("Only (+ a b) supported in body for demo");
                }
            }

            let region = Region::new();
            region.append_block(block);
            region
        },
        &[],
        location
    ));

    module
}

fn main() {
    let code = "(defun add (a b) (+ a b))";
    let func_ast = parse_defun(code);
    let registry = DialectRegistry::new();
    register_all_dialects(&registry);
    let context = Context::new();
    context.append_dialect_registry(&registry);
    context.load_all_available_dialects();

    let module = lower_function(&context, func_ast);

    assert!(module.as_operation().verify());

    println!("{}", module.as_operation().to_string());
}

