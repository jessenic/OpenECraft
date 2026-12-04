//! From the words of a program to its statements. The types are checked on the way:
//! what the parser accepts runs without a fault of type.

use super::blocks::Kind;
use super::lexer::{Placed, Tok};
use super::{address_key, Error, Expr, Func, Io, Op, Stmt, Target, Type, Value, Var};
use openecraft_i18n::tr_fmt;
use std::collections::HashMap;

/// What ends a list of statements.
const ENDS: [&str; 10] = ["END_IF", "ELSIF", "ELSE", "END_CASE", "END_FOR", "END_WHILE", "UNTIL", "END_REPEAT", "END_PROGRAM", "END_VAR"];

/// The binary operators by how strongly they bind, weakest first.
const LEVELS: [&[(&str, Op)]; 7] = [
    &[("OR", Op::Or)],
    &[("XOR", Op::Xor)],
    &[("AND", Op::And), ("&", Op::And)],
    &[("=", Op::Eq), ("<>", Op::Ne)],
    &[("<", Op::Lt), ("<=", Op::Le), (">", Op::Gt), (">=", Op::Ge)],
    &[("+", Op::Add), ("-", Op::Sub)],
    &[("*", Op::Mul), ("/", Op::Div), ("MOD", Op::Mod)],
];

const FUNCTIONS: [(&str, Func, usize); 13] = [
    ("ABS", Func::Abs, 1),
    ("SQRT", Func::Sqrt, 1),
    ("SIN", Func::Sin, 1),
    ("COS", Func::Cos, 1),
    ("TAN", Func::Tan, 1),
    ("EXP", Func::Exp, 1),
    ("LN", Func::Ln, 1),
    ("LOG", Func::Log, 1),
    ("TRUNC", Func::Trunc, 1),
    ("MIN", Func::Min, 2),
    ("MAX", Func::Max, 2),
    ("LIMIT", Func::Limit, 3),
    ("SEL", Func::Sel, 3),
];

pub(super) fn type_named(name: &str) -> Option<Type> {
    Some(match name {
        "BOOL" => Type::Bool,
        "SINT" | "INT" | "DINT" | "LINT" | "USINT" | "UINT" | "UDINT" | "ULINT" | "BYTE" | "WORD" | "DWORD" | "LWORD" => Type::Int,
        "REAL" | "LREAL" => Type::Real,
        "TIME" | "LTIME" => Type::Time,
        _ => return None,
    })
}

fn numeric(t: Type) -> bool {
    matches!(t, Type::Int | Type::Real)
}

/// The type of `a op b`; none where the operator does not take them.
fn result(op: Op, a: Type, b: Type) -> Option<Type> {
    use Type::*;
    let both = |t: Type| a == t && b == t;
    let numbers = numeric(a) && numeric(b);
    let number = if both(Int) { Int } else { Real };
    match op {
        Op::Or | Op::Xor | Op::And => (both(Bool) || both(Int)).then_some(a),
        Op::Eq | Op::Ne => (both(Bool) || both(Time) || numbers).then_some(Bool),
        Op::Lt | Op::Le | Op::Gt | Op::Ge => (both(Time) || numbers).then_some(Bool),
        Op::Add | Op::Sub if both(Time) => Some(Time),
        Op::Mul if (a == Time && numeric(b)) || (numeric(a) && b == Time) => Some(Time),
        Op::Div if a == Time && numeric(b) => Some(Time),
        Op::Mod => both(Int).then_some(Int),
        Op::Add | Op::Sub | Op::Mul | Op::Div => numbers.then_some(number),
    }
}

pub(super) struct Parser {
    toks: Vec<Placed>,
    at: usize,
    pub vars: Vec<Var>,
    /// Names in capitals and addresses to their variable.
    pub names: HashMap<String, usize>,
    addresses: HashMap<String, usize>,
}

type Typed = (Expr, Type);

impl Parser {
    pub fn new(toks: Vec<Placed>, io: &[Io]) -> Parser {
        let mut p = Parser { toks, at: 0, vars: Vec::new(), names: HashMap::new(), addresses: HashMap::new() };
        for point in io {
            let slot = p.vars.len();
            p.vars.push(Var { name: point.name.clone(), ty: point.ty, address: Some(point.address.clone()), block: None, init: Value::zero(point.ty) });
            p.names.entry(point.name.to_uppercase()).or_insert(slot);
            p.addresses.entry(address_key(&point.address)).or_insert(slot);
        }
        p
    }

    fn line(&self) -> usize {
        self.toks.get(self.at).or(self.toks.last()).map_or(1, |t| t.1)
    }

    fn fail<T>(&self, message: String) -> Result<T, Error> {
        Err(Error { line: self.line(), message })
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at).map(|t| &t.0)
    }

    /// The keyword or sign next, in capitals.
    fn word(&self) -> &str {
        match self.peek() {
            Some(Tok::Word(w)) => w,
            Some(Tok::Sign(s)) => s,
            _ => "",
        }
    }

    fn is(&self, word: &str) -> bool {
        self.word() == word
    }

    /// Takes the keyword or sign if it is next.
    fn accept(&mut self, word: &str) -> bool {
        let found = self.is(word);
        self.at += usize::from(found);
        found
    }

    fn found(&self) -> String {
        match self.peek() {
            Some(Tok::Word(w)) => w.clone(),
            Some(Tok::Sign(s)) => (*s).to_string(),
            Some(Tok::Int(v)) => v.to_string(),
            Some(Tok::Real(v)) => v.to_string(),
            Some(Tok::Time(v)) => Value::Time(*v).text(),
            Some(Tok::Address(a)) => format!("%{a}"),
            None => String::new(),
        }
    }

    fn expect(&mut self, word: &str) -> Result<(), Error> {
        if self.accept(word) {
            return Ok(());
        }
        match self.peek() {
            Some(_) => self.fail(tr_fmt!("{} expected instead of {}", word, self.found())),
            None => self.fail(tr_fmt!("{} expected at the end of the program", word)),
        }
    }

    fn name(&mut self) -> Result<String, Error> {
        match self.peek() {
            Some(Tok::Word(w)) if !ENDS.contains(&w.as_str()) => {
                let w = w.clone();
                self.at += 1;
                Ok(w)
            }
            Some(_) => self.fail(tr_fmt!("A name expected instead of {}", self.found())),
            None => self.fail(tr_fmt!("A name expected at the end of the program")),
        }
    }

    /// The name taken last as the program writes it.
    fn written(&self) -> String {
        self.toks[self.at - 1].2.clone()
    }

    fn declare(&mut self, name: &str, var: Var) -> Result<usize, Error> {
        if self.names.contains_key(name) {
            return self.fail(tr_fmt!("{} is declared twice", name));
        }
        self.names.insert(name.to_string(), self.vars.len());
        self.vars.push(var);
        Ok(self.vars.len() - 1)
    }

    /// The variable of a direct address; markers come into being when they are named.
    fn address(&mut self, address: &str) -> Result<usize, Error> {
        let key = address_key(address);
        if let Some(&slot) = self.addresses.get(&key) {
            return Ok(slot);
        }
        if !key.starts_with('M') {
            return self.fail(tr_fmt!("The PLC has no input or output {}", format!("%{address}")));
        }
        let ty = if key.contains('.') { Type::Bool } else { Type::Int };
        self.addresses.insert(key, self.vars.len());
        self.vars.push(Var { name: format!("%{address}"), ty, address: Some(address.to_string()), block: None, init: Value::zero(ty) });
        Ok(self.vars.len() - 1)
    }

    /// `VAR … END_VAR`: `a, b : INT := 5;`, `start AT %I0.0 : BOOL;`, `t1 : TON;`.
    fn declarations(&mut self) -> Result<(), Error> {
        self.at += 1;
        while matches!(self.word(), "RETAIN" | "NON_RETAIN" | "CONSTANT" | "PERSISTENT") {
            self.at += 1;
        }
        while !self.accept("END_VAR") {
            let mut names = vec![(self.name()?, self.written())];
            while self.accept(",") {
                names.push((self.name()?, self.written()));
            }
            let at = if self.accept("AT") {
                let Some(Tok::Address(a)) = self.peek().cloned() else { return self.fail(tr_fmt!("An address expected instead of {}", self.found())) };
                self.at += 1;
                Some(a)
            } else {
                None
            };
            self.expect(":")?;
            let type_name = self.name()?;
            let (ty, block) = match (type_named(&type_name), Kind::named(&type_name)) {
                (Some(ty), _) => (ty, None),
                (None, Some(kind)) => (Type::Bool, Some(kind)),
                (None, None) => return self.fail(tr_fmt!("Unknown type {}", type_name)),
            };
            let init = if self.accept(":=") {
                let (e, found) = self.expr()?;
                let Expr::Lit(v) = self.fit(e, found, ty)? else { return self.fail(tr_fmt!("The first value of a variable has to be a constant")) };
                v
            } else {
                Value::zero(ty)
            };
            self.expect(";")?;
            for (name, written) in names {
                match &at {
                    // A name for an input or output of the PLC, or for a marker.
                    Some(address) if block.is_none() => {
                        let slot = self.address(address)?;
                        if self.names.insert(name.clone(), slot).is_some() {
                            return self.fail(tr_fmt!("{} is declared twice", name));
                        }
                        if self.vars[slot].name.starts_with('%') {
                            self.vars[slot].name = written;
                        }
                    }
                    _ => {
                        self.declare(&name, Var { name: written, ty, address: None, block, init })?;
                    }
                }
            }
        }
        Ok(())
    }

    /// The whole program: declarations and statements.
    pub fn program(&mut self) -> Result<Vec<Stmt>, Error> {
        let mut code = Vec::new();
        while self.peek().is_some() {
            match self.word() {
                "PROGRAM" => {
                    self.at += 1;
                    self.name()?;
                }
                "END_PROGRAM" => self.at += 1,
                w if w.starts_with("VAR") => self.declarations()?,
                _ => {
                    let before = self.at;
                    code.extend(self.statements()?);
                    if self.at == before {
                        return self.fail(tr_fmt!("Unexpected {}", self.found()));
                    }
                }
            }
        }
        Ok(code)
    }

    fn statements(&mut self) -> Result<Vec<Stmt>, Error> {
        let mut out = Vec::new();
        loop {
            while self.accept(";") {}
            // The labels of CASE start with a number.
            if self.peek().is_none() || ENDS.contains(&self.word()) || matches!(self.peek(), Some(Tok::Int(_))) || self.is("-") || self.word().starts_with("VAR") || self.is("PROGRAM") {
                return Ok(out);
            }
            out.push(self.statement()?);
        }
    }

    fn statement(&mut self) -> Result<Stmt, Error> {
        let line = self.line();
        match self.word() {
            "IF" => self.if_(),
            "CASE" => self.case(),
            "FOR" => self.for_(),
            "WHILE" => {
                self.at += 1;
                let cond = self.condition()?;
                self.expect("DO")?;
                let body = self.statements()?;
                self.expect("END_WHILE")?;
                Ok(Stmt::While(cond, body, line))
            }
            "REPEAT" => {
                self.at += 1;
                let body = self.statements()?;
                self.expect("UNTIL")?;
                let cond = self.condition()?;
                self.expect("END_REPEAT")?;
                Ok(Stmt::Repeat(body, cond, line))
            }
            "EXIT" => {
                self.at += 1;
                Ok(Stmt::Exit)
            }
            "RETURN" => {
                self.at += 1;
                Ok(Stmt::Return)
            }
            _ => self.assignment(),
        }
    }

    /// An expression of the type wanted.
    fn typed(&mut self, wanted: Type) -> Result<Expr, Error> {
        let (e, ty) = self.expr()?;
        self.fit(e, ty, wanted)
    }

    /// An expression that is true or false.
    fn condition(&mut self) -> Result<Expr, Error> {
        self.typed(Type::Bool)
    }

    fn if_(&mut self) -> Result<Stmt, Error> {
        self.at += 1;
        let mut branches = Vec::new();
        loop {
            let cond = self.condition()?;
            self.expect("THEN")?;
            branches.push((cond, self.statements()?));
            if !self.accept("ELSIF") {
                break;
            }
        }
        let otherwise = if self.accept("ELSE") { self.statements()? } else { Vec::new() };
        self.expect("END_IF")?;
        Ok(Stmt::If(branches, otherwise))
    }

    fn whole(&mut self) -> Result<i64, Error> {
        let negative = self.accept("-");
        match self.peek() {
            Some(Tok::Int(v)) => {
                let v = *v;
                self.at += 1;
                Ok(if negative { -v } else { v })
            }
            _ => self.fail(tr_fmt!("A whole number expected instead of {}", self.found())),
        }
    }

    fn case(&mut self) -> Result<Stmt, Error> {
        self.at += 1;
        let on = self.typed(Type::Int)?;
        self.expect("OF")?;
        let mut cases = Vec::new();
        while matches!(self.peek(), Some(Tok::Int(_))) || self.is("-") {
            let mut labels = Vec::new();
            loop {
                let from = self.whole()?;
                let to = if self.accept("..") { self.whole()? } else { from };
                labels.push((from, to));
                if !self.accept(",") {
                    break;
                }
            }
            self.expect(":")?;
            cases.push((labels, self.statements()?));
        }
        let otherwise = if self.accept("ELSE") { self.statements()? } else { Vec::new() };
        self.expect("END_CASE")?;
        Ok(Stmt::Case(on, cases, otherwise))
    }

    fn for_(&mut self) -> Result<Stmt, Error> {
        let line = self.line();
        self.at += 1;
        let name = self.name()?;
        let Some(&var) = self.names.get(&name).filter(|&&v| self.vars[v].ty == Type::Int && self.vars[v].block.is_none()) else {
            return self.fail(tr_fmt!("{} is not a variable for whole numbers", name));
        };
        self.expect(":=")?;
        let from = self.typed(Type::Int)?;
        self.expect("TO")?;
        let to = self.typed(Type::Int)?;
        let by = if self.accept("BY") { self.typed(Type::Int)? } else { Expr::Lit(Value::Int(1)) };
        self.expect("DO")?;
        let body = self.statements()?;
        self.expect("END_FOR")?;
        Ok(Stmt::For { var, from, to, by, body, line })
    }

    /// `x := …;`, `t1.IN := …;` or the call of a block `t1(IN := …, Q => x);`.
    fn assignment(&mut self) -> Result<Stmt, Error> {
        let slot = match self.peek().cloned() {
            Some(Tok::Address(a)) => {
                self.at += 1;
                self.address(&a)?
            }
            _ => {
                let name = self.name()?;
                match self.names.get(&name) {
                    Some(&slot) => slot,
                    None => return self.fail(tr_fmt!("Unknown variable {}", name)),
                }
            }
        };
        let block = self.vars[slot].block;
        if let (Some(kind), true) = (block, self.is("(")) {
            return self.call(slot, kind);
        }
        let (target, ty) = match block {
            Some(kind) => {
                self.expect(".")?;
                let field = self.name()?;
                match kind.field(&field) {
                    Some((f, ty, true)) => (Target::Field(slot, f), ty),
                    _ => return self.fail(tr_fmt!("{} has no input {}", kind.name(), field)),
                }
            }
            None => (Target::Var(slot), self.vars[slot].ty),
        };
        self.expect(":=")?;
        let value = self.typed(ty)?;
        self.expect(";")?;
        Ok(Stmt::Assign(target, value))
    }

    fn call(&mut self, slot: usize, kind: Kind) -> Result<Stmt, Error> {
        self.at += 1;
        let (mut inputs, mut outputs) = (Vec::new(), Vec::new());
        while !self.accept(")") {
            let field = self.name()?;
            let Some((f, ty, input)) = kind.field(&field) else { return self.fail(tr_fmt!("{} has no input or output {}", kind.name(), field)) };
            if self.accept("=>") {
                let name = self.name()?;
                let Some(&var) = self.names.get(&name).filter(|&&v| self.vars[v].block.is_none()) else { return self.fail(tr_fmt!("Unknown variable {}", name)) };
                let to = self.vars[var].ty;
                let value = self.fit(Expr::Field(slot, f), ty, to)?;
                outputs.push((var, value));
            } else if input {
                self.expect(":=")?;
                inputs.push((f, self.typed(ty)?));
            } else {
                return self.fail(tr_fmt!("{} has no input {}", kind.name(), field));
            }
            if !self.accept(",") && !self.is(")") {
                return self.fail(tr_fmt!("{} expected instead of {}", ")", self.found()));
            }
        }
        self.expect(";")?;
        Ok(Stmt::Call { slot, kind, inputs, outputs })
    }

    /// The expression as the type wanted: whole and real numbers turn into each
    /// other, nothing else does.
    fn fit(&self, e: Expr, found: Type, wanted: Type) -> Result<Expr, Error> {
        if found == wanted {
            return Ok(e);
        }
        if !(numeric(found) && numeric(wanted)) {
            return self.fail(tr_fmt!("{} found where {} is expected", found.name(), wanted.name()));
        }
        Ok(match e {
            Expr::Lit(v) => Expr::Lit(v.cast(wanted)),
            e => Expr::Cast(wanted, Box::new(e)),
        })
    }

    pub(super) fn expr(&mut self) -> Result<Typed, Error> {
        self.binary(0)
    }

    fn binary(&mut self, level: usize) -> Result<Typed, Error> {
        let Some(ops) = LEVELS.get(level) else { return self.unary() };
        let (mut left, mut ty) = self.binary(level + 1)?;
        while let Some(&(sign, op)) = ops.iter().find(|(sign, _)| self.is(sign)) {
            self.at += 1;
            let (right, right_ty) = self.binary(level + 1)?;
            let Some(to) = result(op, ty, right_ty) else {
                return self.fail(tr_fmt!("{} does not take {} and {}", sign, ty.name(), right_ty.name()));
            };
            left = Expr::Bin(op, Box::new(left), Box::new(right));
            ty = to;
        }
        Ok((left, ty))
    }

    fn unary(&mut self) -> Result<Typed, Error> {
        if self.accept("NOT") {
            let (e, ty) = self.unary()?;
            if !matches!(ty, Type::Bool | Type::Int) {
                return self.fail(tr_fmt!("{} found where {} is expected", ty.name(), Type::Bool.name()));
            }
            return Ok((Expr::Not(Box::new(e)), ty));
        }
        if self.accept("-") {
            let (e, ty) = self.unary()?;
            if ty == Type::Bool {
                return self.fail(tr_fmt!("{} found where {} is expected", ty.name(), Type::Real.name()));
            }
            return Ok(match e {
                Expr::Lit(v) => (Expr::Lit(v.negated()), ty),
                e => (Expr::Neg(Box::new(e)), ty),
            });
        }
        self.accept("+");
        self.primary()
    }

    fn primary(&mut self) -> Result<Typed, Error> {
        let Some(tok) = self.peek().cloned() else { return self.fail(tr_fmt!("A value expected at the end of the program")) };
        self.at += 1;
        match tok {
            Tok::Int(v) => Ok((Expr::Lit(Value::Int(v)), Type::Int)),
            Tok::Real(v) => Ok((Expr::Lit(Value::Real(v)), Type::Real)),
            Tok::Time(v) => Ok((Expr::Lit(Value::Time(v)), Type::Time)),
            Tok::Address(a) => {
                let slot = self.address(&a)?;
                Ok((Expr::Var(slot), self.vars[slot].ty))
            }
            Tok::Sign("(") => {
                let inner = self.expr()?;
                self.expect(")")?;
                Ok(inner)
            }
            Tok::Word(w) => self.named(&w),
            Tok::Sign(_) => {
                self.at -= 1;
                self.fail(tr_fmt!("A value expected instead of {}", self.found()))
            }
        }
    }

    /// What a name in an expression stands for: a truth value, a function, a
    /// variable or the output of a block.
    fn named(&mut self, w: &str) -> Result<Typed, Error> {
        match w {
            "TRUE" => return Ok((Expr::Lit(Value::Bool(true)), Type::Bool)),
            "FALSE" => return Ok((Expr::Lit(Value::Bool(false)), Type::Bool)),
            _ => {}
        }
        if self.is("(") {
            return self.function(w);
        }
        let Some(&slot) = self.names.get(w) else {
            self.at -= 1;
            return self.fail(tr_fmt!("Unknown variable {}", w));
        };
        let Some(kind) = self.vars[slot].block else { return Ok((Expr::Var(slot), self.vars[slot].ty)) };
        self.expect(".")?;
        let field = self.name()?;
        match kind.field(&field) {
            Some((f, ty, _)) => Ok((Expr::Field(slot, f), ty)),
            None => self.fail(tr_fmt!("{} has no input or output {}", kind.name(), field)),
        }
    }

    fn function(&mut self, name: &str) -> Result<Typed, Error> {
        self.at += 1;
        let mut args = Vec::new();
        while !self.accept(")") {
            args.push(self.expr()?);
            if !self.accept(",") && !self.is(")") {
                return self.fail(tr_fmt!("{} expected instead of {}", ")", self.found()));
            }
        }
        // Conversions: INT_TO_REAL, REAL_TO_INT, TIME_TO_REAL, …
        if let Some(to) = name.split_once("_TO_").and_then(|(from, to)| type_named(from).and(type_named(to))) {
            let [(e, _)] = <[Typed; 1]>::try_from(args).map_err(|_| Error { line: self.line(), message: tr_fmt!("{} takes {} values", name, 1) })?;
            return Ok((Expr::Cast(to, Box::new(e)), to));
        }
        let Some(&(_, func, count)) = FUNCTIONS.iter().find(|f| f.0 == name) else { return self.fail(tr_fmt!("Unknown function {}", name)) };
        if args.len() != count {
            return self.fail(tr_fmt!("{} takes {} values", name, count));
        }
        // SEL chooses by a truth value; everything else works on numbers, the
        // functions that choose among their values also on times.
        let chooser = usize::from(func == Func::Sel);
        let first = args[chooser].1;
        let same = args[chooser..].iter().all(|a| a.1 == first) && first != Type::Bool;
        let numbers = args[chooser..].iter().all(|a| numeric(a.1));
        let chooses = matches!(func, Func::Abs | Func::Min | Func::Max | Func::Limit | Func::Sel);
        if (chooser == 1 && args[0].1 != Type::Bool) || !(numbers || (chooses && same)) {
            return self.fail(tr_fmt!("{} does not take these values", name));
        }
        let ty = match func {
            _ if chooses && same => first,
            Func::Trunc => Type::Int,
            _ => Type::Real,
        };
        let mut values = Vec::new();
        for (i, (e, found)) in args.into_iter().enumerate() {
            // Whole and real numbers mixed are all real.
            values.push(if i >= chooser && chooses && !same { self.fit(e, found, Type::Real)? } else { e });
        }
        Ok((Expr::Call(func, values), ty))
    }
}
