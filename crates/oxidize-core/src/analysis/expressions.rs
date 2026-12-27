use super::*;
impl Scope<'_> {
    pub(super) fn integer(&mut self, e: &Py, calls: bool) -> Check<Expr> {
        let (ty, expr) = self.expr(e, calls)?;
        if ty != Type::Int {
            return Err(self.error(e, "Expected an integer."));
        }
        Ok(expr)
    }
    pub(super) fn expr(&mut self, e: &Py, calls: bool) -> Check<(Type, Expr)> {
        if let Some(n) = literal(e) {
            return Ok((Type::Int, Expr::Number(n)));
        }
        if let Some(n) = decimal(e) {
            return Ok((Type::Float, Expr::Float(n)));
        }
        Ok(match e{
            Py::Constant(c)=>match &c.value {
                ast::Constant::Str(s)=>(Type::Text,Expr::Text(s.clone())),
                ast::Constant::Bool(b)=>(Type::Bool,Expr::Bool(*b)),
                _=>return Err(self.error(e,"Use an i64 integer, finite decimal, boolean or string.")),
            },
            Py::Name(n)=>{
                let id=n.id.as_str();
                if self.moved.contains(id){
                    let mut d=self.error(e,&format!("'{id}' was moved. Python would keep two aliases. Rust needs a single owner here. Use the new name."));
                    d.kind="ownership";return Err(d)
                }
                (*self.names.get(id).ok_or_else(||self.error(e,&format!("Unknown variable '{id}'. Define it first.")))?,Expr::Name(id.into()))
            }
            Py::List(l)=>{
                let items=l.elts.iter().map(|item|self.expr(item,false)).collect::<Check<Vec<_>>>()?;
                if items.iter().all(|(t,_)|*t==Type::Int){
                    (Type::List,Expr::List(items.into_iter().map(|(_,x)|x).collect()))
                } else {
                    if items.iter().any(|(t,_)|matches!(t,Type::List|Type::Mixed|Type::Dict|Type::Item)){return Err(self.error(e,"Nested lists are unsupported."))}
                    self.program.mixed=true;
                    (Type::Mixed,Expr::Mixed(items))
                }
            }
            Py::ListComp(c) if c.generators.len()==1=>{
                let g=&c.generators[0];
                if g.is_async||g.ifs.len()>1{return Err(self.error(e,"Use a single synchronous loop and at most one filter."))}
                let id=name(&g.target).ok_or_else(||self.error(e,"Use one comprehension variable."))?;
                self.fresh(id,e)?;
                let (iter,ty)=self.iterable(&g.iter)?;
                self.names.insert(id.into(),ty);
                let filter=g.ifs.first().map(|x|self.condition(x).map(Box::new)).transpose()?;
                let item=self.integer(&c.elt,false)?;
                self.names.remove(id);
                (Type::List,Expr::Comprehension(id.into(),Box::new(iter),filter,Box::new(item)))
            }
            Py::Dict(d)=>{
                let mut items=Vec::new();
                for (key,value) in d.keys.iter().zip(&d.values){
                    let Some(Py::Constant(k))=key else{return Err(self.error(e,"Use literal string keys."))};
                    let ast::Constant::Str(key)=&k.value else{return Err(self.error(e,"Use literal string keys."))};
                    let (ty,x)=self.expr(value,false)?;
                    if !matches!(ty,Type::Int|Type::Float|Type::Bool|Type::Text){return Err(self.error(value,"Use scalar dictionary values."))}
                    if items.iter().any(|(k,_,_)|k==key){return Err(self.error(e,"Use unique dictionary keys."))}items.push((key.clone(),ty,x))
                }
                self.program.mixed=true;
                {self.program.dict=true;(Type::Dict,Expr::Dict(items))}
            }
            Py::Subscript(s)=>{
                let (ty,base)=self.expr(&s.value,false)?;
                if ty==Type::Dict{
                    let (key_type,key)=self.expr(&s.slice,false)?;
                    if key_type!=Type::Text{return Err(self.error(e,"Use a string key."))}
                    return Ok((Type::Item,Expr::Lookup(Box::new(base),Box::new(key))))
                }
                let result=match ty{Type::List=>Type::Int,Type::Mixed=>Type::Item,_=>return Err(self.error(e,"Index an integer or mixed list."))};
                self.program.index=true;
                (result,Expr::Index(Box::new(base),Box::new(self.integer(&s.slice,false)?)))
            }
            Py::Compare(c) if c.ops.len()==1=>{
                let (ty,left)=self.expr(&c.left,false)?;
                let (other,right)=self.expr(&c.comparators[0],false)?;
                if ty!=other||matches!(ty,Type::Item|Type::Mixed|Type::Dict){return Err(self.error(e,"Compare values of the same scalar type."))}
                use ast::CmpOp::*;
                let op=match c.ops[0]{Eq=>"==",NotEq=>"!=",Lt=>"<",LtE=>"<=",Gt=>">",GtE=>">=",_=>return Err(self.error(e,"Use an equality or order comparison."))};
                (Type::Bool,Expr::Compare(Box::new(left),op,Box::new(right)))
            }
            Py::BoolOp(b)=>{
                let values=b.values.iter().map(|x|self.condition(x)).collect::<Check<_>>()?;
                (Type::Bool,Expr::Logic(values,b.op==ast::BoolOp::And))
            }
            Py::UnaryOp(u) if u.op==ast::UnaryOp::Not=>(Type::Bool,Expr::Not(Box::new(self.condition(&u.operand)?))),
            Py::IfExp(i)=>{
                let condition=self.condition(&i.test)?;
                let (ty,yes)=self.expr(&i.body,false)?;
                let (no_ty,no)=self.expr(&i.orelse,false)?;
                if no_ty!=ty||!matches!(ty,Type::Int|Type::Float|Type::Bool|Type::Text){return Err(self.error(e,"Both alternatives must have the same scalar type."))}
                (ty,Expr::Select(Box::new(condition),Box::new(yes),Box::new(no)))
            }
            Py::JoinedStr(s)=>{
                let mut parts=Vec::new();
                for part in &s.values{
                    let value=match part{
                        Py::FormattedValue(v) if v.format_spec.is_none() && v.conversion==ast::ConversionFlag::None=>v.value.as_ref(),
                        Py::Constant(_)=>part,
                        _=>return Err(self.error(part,"Use a simple f-string without formatting flags.")),
                    };
                    parts.push(self.expr(value,false)?)
                }
                (Type::Text,Expr::Format(parts,false))
            }
            Py::BinOp(b) if b.op==ast::Operator::Mod=>{
                self.program.modulo=true;
                (Type::Int,Expr::Mod(Box::new(self.integer(&b.left,false)?),Box::new(self.integer(&b.right,false)?)))
            }
            Py::BinOp(b)=>{
                let op=match b.op{ast::Operator::Add=>'+',ast::Operator::Sub=>'-',ast::Operator::Mult=>'*',ast::Operator::Div=>'/',_=>return Err(self.error(e,"Use +, -, * or / for numeric expressions."))};
                let (a,left)=self.expr(&b.left,calls)?;
                let (z,right)=self.expr(&b.right,calls)?;
                if op=='+' && a==Type::Text && z==Type::Text{return Ok((Type::Text,Expr::Format(vec![(a,left),(z,right)],false)))}
                if !matches!(a,Type::Float|Type::Int)||!matches!(z,Type::Float|Type::Int){
                    return Err(self.error(e,"Both operands must be numbers."))
                }
                if op=='/' && matches!(right,Expr::Number(0)|Expr::Float(0.0)){return Err(self.error(&*b.right,"Division by zero."))}
                let float=op=='/'||a==Type::Float||z==Type::Float;
                let promote=|ty,x|Box::new(if float&&ty==Type::Int{Expr::ToFloat(Box::new(x))}else{x});
                (if float{Type::Float}else{Type::Int},Expr::Math(promote(a,left),op,promote(z,right)))
            }
            Py::Call(c) if c.keywords.is_empty()=>self.call(c,calls)?,
            Py::Yield(_)|Py::YieldFrom(_)=>return Err(self.error(e,"Generators and yield are unsupported.")),
            _=>return Err(self.error(e,"Unsupported expression. Try integers, strings, integer lists or a single-argument call.")),
        })
    }
}
