use super::*;

pub(super) fn numeric((ty, x): (Type, Expr)) -> (Type, Expr) {
    if ty == Type::Bool {
        (Type::Int, Expr::AsInt(Box::new(x)))
    } else {
        (ty, x)
    }
}
impl Scope<'_> {
    pub(super) fn compare(&mut self, c: &ast::ExprCompare) -> Check<(Type, Expr)> {
        if let [op @ (ast::CmpOp::In | ast::CmpOp::NotIn)] = c.ops.as_slice() {
            let (needle, x) = numeric(self.expr(&c.left, false)?);
            let (haystack, y) = self.expr(&c.comparators[0], false)?;
            if !matches!(
                (needle, haystack),
                (Type::Int, Type::List | Type::Set | Type::FrozenSet)
                    | (Type::Text, Type::Text | Type::Map(_))
            ) {
                return Err(self.error(c,"Use an integer in an integer list, a substring in a string, or a key in a typed dictionary.").classified("OX200"));
            }
            let found = Expr::Contains(haystack, Box::new(x), Box::new(y));
            return Ok((
                Type::Bool,
                if *op == ast::CmpOp::In {
                    found
                } else {
                    Expr::Not(Box::new(found))
                },
            ));
        }
        let mut operands = vec![numeric(self.expr(&c.left, false)?)];
        let mut ops = Vec::new();
        for (op, expr) in c.ops.iter().zip(&c.comparators) {
            use ast::CmpOp::*;
            let op=match op {Eq=>"==",NotEq=>"!=",Lt=>"<",LtE=>"<=",Gt=>">",GtE=>">=",_=>return Err(self.error(c,"Use ==, !=, <, <=, > or >= here. Identity and membership require different Rust operations."))};
            let (right, x) = numeric(self.expr(expr, false)?);
            let left = operands.last().unwrap().0;
            match (left,right){
                (Type::Int,Type::Float)|(Type::Float,Type::Int)=>self.program.compare_numeric=true,
                (a,b) if a==b && matches!(a,Type::Int|Type::Float|Type::Text|Type::List)=>(),
                _=>return Err(self.error(expr,"Use two numbers, two strings or two integer lists. Convert text with int(text) before comparing it with an integer.")),
            }
            ops.push(op);
            operands.push((right, x))
        }
        Ok((Type::Bool, Expr::Chain(operands, ops)))
    }
    pub(super) fn binary(&mut self, b: &ast::ExprBinOp, calls: bool) -> Check<(Type, Expr)> {
        use ast::Operator::*;
        let (a, left) = numeric(self.expr(&b.left, calls)?);
        let (z, right) = numeric(self.expr(&b.right, calls)?);
        if b.op == Add && a == Type::Text && z == Type::Text {
            return Ok((Type::Text, Expr::Format(vec![(a, left), (z, right)], false)));
        }
        let (left, right) = (Box::new(left), Box::new(right));
        match (b.op,a,z) {
            (BitAnd|BitOr|BitXor|Sub,Type::Set|Type::FrozenSet,Type::Set|Type::FrozenSet)=>{
                let op=match b.op {BitAnd=>'&',BitOr=>'|',BitXor=>'^',_=>'-'};
                return Ok((a,Expr::SetOp(left,op,right)))
            }
            (BitAnd|BitOr|BitXor,Type::Int,Type::Int)=>{
                if matches!((&*left,&*right),(Expr::AsInt(_),Expr::AsInt(_))){return Err(self.error(b,"Use and/or for boolean operands without side effects, or convert the inputs to integers first."))}
                return Ok((Type::Int,Expr::Math(left,match b.op{BitAnd=>'&',BitOr=>'|',_=>'^'},right)))
            }
            (Add,Type::List,Type::List)=>return Ok((Type::List,Expr::Concat(left,right))),
            (Mult,Type::Text,Type::Int)|(Mult,Type::Int,Type::Text)=>return Ok((Type::Text,Expr::Repeat(left,right,a==Type::Int))),
            (FloorDiv,Type::Int,Type::Int)=>{self.program.floor=true;return Ok((Type::Int,Expr::Floor(left,right)))},
            (Mod,Type::Int,Type::Int)=>{self.program.modulo=true;return Ok((Type::Int,Expr::Mod(left,right)))},
            (Pow,Type::Int,Type::Int)=>{
                if literal(&b.right).is_some_and(|n|n<0){return Err(self.error(&*b.right,"Negative powers return floats in Python. Use 1 / (base ** positive_exponent)."))}
                return Ok((Type::Int,Expr::Pow(left,right)))
            }
            (_,Type::Int|Type::Float,Type::Int|Type::Float)=>(),
            _=>return Err(self.error(b,"Use numbers for arithmetic, two lists or strings for +, or a string and a count for *.")),
        }
        let op=match b.op{Add=>'+',Sub=>'-',Mult=>'*',Div=>'/',_=>return Err(self.error(b,"Use +, -, * or /. Floor division, remainder and powers currently require integer operands."))};
        if op == '/' && matches!(*right, Expr::Number(0) | Expr::Float(0.0)) {
            return Err(self.error(&*b.right, "Division by zero."));
        }
        let float = op == '/' || a == Type::Float || z == Type::Float;
        let promote = |ty, x| {
            if float && ty == Type::Int {
                Box::new(Expr::ToFloat(x))
            } else {
                x
            }
        };
        Ok((
            if float { Type::Float } else { Type::Int },
            Expr::Math(promote(a, left), op, promote(z, right)),
        ))
    }
}
