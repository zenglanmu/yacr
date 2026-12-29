impl Parser<'_> {

    fn type_name(&mut self) -> CadResult<TypeName> {
        let span = self.span();
        let ident = self.ident()?;
        let name = ident.name.to_ascii_lowercase();
        match name.as_str() {
            "integer" | "int" => Ok(TypeName::Integer),
            "real" | "double" | "float" => Ok(TypeName::Real),
            "text" | "varchar" | "char" | "string" => Ok(TypeName::Text),
            "boolean" | "bool" => Ok(TypeName::Boolean),
            "geometry" => Ok(TypeName::Geometry),
            "json" => Ok(TypeName::Json),
            other => Err(syntax(
                self.text,
                span.start as usize,
                &format!("unknown type '{other}'"),
            )),
        }
    }
}
