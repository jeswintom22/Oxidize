use super::*;
impl Scope<'_> {
    pub(super) fn integer(&mut self, e: &Py, calls: bool) -> Check<Expr> {
        let (ty, expr) = self.expr(e, calls)?;
        if ty != Type::Int {
            return Err(self
                .error(
                    e,
                    "Expected an integer. Use int(text) for a string of digits.",
                )
                .classified("OX200"));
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
                if !self.frozen.contains(id){self.program.outside_loop.insert(id.into());}
                if self.moved.contains(id){
                    let mut d=self.error(e,&format!("'{id}' was moved. Python would keep two aliases. Rust needs a single owner here. Use the new name."));
                    d.kind="ownership";d.code="OX300";return Err(d)
                }
                (*self.names.get(id).ok_or_else(||self.error(e,&format!("Unknown variable '{id}'. Define it in this scope first.")).classified("OX201"))?,Expr::Name(self.owner(id)))
            }
            Py::List(l)=>{
                let items=l.elts.iter().map(|item|self.expr(item,false)).collect::<Check<Vec<_>>>()?;
                if items.iter().all(|(t,_)|*t==Type::Int){
                    (Type::List,Expr::List(items.into_iter().map(|(_,x)|x).collect()))
                } else {
                    if items.iter().any(|(t,_)|matches!(t,Type::List|Type::Set|Type::FrozenSet|Type::Mixed|Type::Dict|Type::Map(_)|Type::Item)){return Err(self.error(e,"Nested lists are unsupported."))}
                    self.program.mixed=true;
                    (Type::Mixed,Expr::Mixed(items))
                }
            }
            Py::Set(s)=>{
                let items=s.elts.iter().map(|item|self.integer(item,false)).collect::<Check<Vec<_>>>()?;
                (Type::Set,Expr::Set(items))
            }
            Py::ListComp(c) if c.generators.len()==1=>{
                let g=&c.generators[0];
                if g.is_async{return Err(self.error(e,"Use a synchronous loop in this comprehension."))}
                let id=name(&g.target).ok_or_else(||self.error(e,"Use one comprehension variable."))?;
                self.fresh(id,e)?;
                let (iter,ty)=self.iterable(&g.iter)?;
                self.names.insert(id.into(),ty);
                let filter=match g.ifs.as_slice(){
                    []=>None,[one]=>Some(Box::new(self.condition(one)?)),
                    many=>Some(Box::new(Expr::Logic(many.iter().map(|x|self.condition(x)).collect::<Check<_>>()?,true)))
                };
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
                    items.push((key.clone(),ty,x))
                }
                if let Some((_,first,_))=items.first(){
                    if items.iter().all(|(_,t,_)| t==first){
                        let mut keys=Vec::new();
                        for (key,_,_) in &items {
                            if !keys.contains(key){keys.push(key.clone())}
                        }
                        let index=self.program.maps.len();
                        self.program.maps.push((*first,keys));
                        return Ok((Type::Map(index),Expr::Map(items)))
                    }
                }
                self.program.mixed=true;
                {self.program.dict=true;(Type::Dict,Expr::Dict(items))}
            }
            Py::Subscript(s)=>{
                let (ty,base)=self.expr(&s.value,false)?;
                if matches!(ty,Type::Dict|Type::Map(_)){
                    let (key_type,key)=self.expr(&s.slice,false)?;
                    if key_type!=Type::Text{return Err(self.error(e,"Use a string key."))}
                    if let Type::Map(index)=ty {
                        return Ok((self.program.maps[index].0,Expr::MapRead(Box::new(base),Box::new(key))))
                    }
                    return Ok((Type::Item,Expr::Lookup(Box::new(base),Box::new(key))))
                }
                if let Py::Slice(slice)=s.slice.as_ref(){
                    if !matches!(ty,Type::List|Type::Text|Type::Mixed){return Err(self.error(e,"Slice a list or a string."))}
                    if slice.step.as_deref().and_then(literal)==Some(0){return Err(self.error(slice,"Slice step cannot be zero. Try -1 to reverse the sequence."))}
                    let mut bound=|v:&Option<Box<Py>>|v.as_deref().map(|x|self.integer(x,false)).transpose();
                    let bounds=[bound(&slice.lower)?,bound(&slice.upper)?,bound(&slice.step)?];
                    self.program.slice=true;
                    return Ok((ty,Expr::Slice(ty,Box::new(base),Box::new(bounds))))
                }
                if ty==Type::Text{
                    self.program.index=true;
                    return Ok((ty,Expr::CharAt(Box::new(base),Box::new(self.integer(&s.slice,false)?))))
                }
                let result=match ty{Type::List=>Type::Int,Type::Mixed=>Type::Item,_=>return Err(self.error(e,"Index an integer or mixed list."))};
                self.program.index=true;
                (result,Expr::Index(Box::new(base),Box::new(self.integer(&s.slice,false)?)))
            }
            Py::Compare(c)=>self.compare(c)?,
            Py::BoolOp(b)=>{
                let mut values=Vec::new();
                let mut ty=None;
                for item in &b.values {
                    let (t,x)=self.expr(item,false)?;
                    if !matches!(t,Type::Bool|Type::Int|Type::Float|Type::Text) || ty.is_some_and(|a|a!=t){
                        return Err(self.error(item,"Python returns an operand from and/or. Use matching scalar types, or use this expression as an if condition."))
                    }
                    ty=Some(t); values.push(x)
                }
                let and=b.op==ast::BoolOp::And;
                let t=ty.unwrap();
                (t,if t==Type::Bool {Expr::Logic(values,and)}else{Expr::Choice(t,values,and)})
            }
            Py::UnaryOp(u) if u.op==ast::UnaryOp::Invert=>{
                let int=self.integer(&u.operand,false)?;
                (Type::Int,Expr::Math(Box::new(int),'^',Box::new(Expr::Number(-1))))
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
                    let part=self.expr(value,false)?;
                    if matches!(part.0,Type::Set|Type::FrozenSet){return Err(self.error(value,"Set display order differs across runtimes. Format sorted(set) instead."))}
                    parts.push(part)
                }
                (Type::Text,Expr::Format(parts,false))
            }
            Py::UnaryOp(u) if matches!(u.op,ast::UnaryOp::USub|ast::UnaryOp::UAdd)=>{
                let (t,x)=numeric(self.expr(&u.operand,false)?);
                let zero=match t { Type::Int=>Expr::Number(0),Type::Float=>Expr::Float(0.),_=>return Err(self.error(e,"Unary signs need a number.")) };
                (t,if u.op==ast::UnaryOp::USub {Expr::Math(Box::new(zero),'-',Box::new(x))}else{x})
            }
            Py::BinOp(b)=>self.binary(b,calls)?,
              Py::Call(c)=>self.call(c,calls)?,
            Py::Yield(_)|Py::YieldFrom(_)=>return Err(self.error(e,"Generators and yield are unsupported.")),
            _=>return Err(self.error(e,"Unsupported expression. Try integers, strings, integer lists or a single-argument call.")),
        })
    }
}
