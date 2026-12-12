use std::{error, ops::Add};

use crate::parser;

#[derive(Debug, PartialEq)]
pub struct Program {
    function_definition: Function,
}

#[derive(Debug, PartialEq)]
pub struct Function {
    identifier: Identifier,
    body: Vec<Instruction>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Instruction {
    Return {
        val: Val,
    },
    Unary {
        operator: UnaryOperator,
        src: Val,
        /// The dst of a unary operation must be a temporary variable
        dst: Val,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Constant(i64),
    Var(Identifier),
}

#[derive(Debug, PartialEq, Clone)]
pub enum UnaryOperator {
    Complement,
    Negate,
}

pub type Identifier = String;

pub struct TackyGenerator {
    int_count: u64,
}

impl TackyGenerator {
    pub fn new() -> Self {
        Self { int_count: 0 }
    }
    fn make_temporary(&mut self) -> Result<Identifier, Box<dyn error::Error>> {
        let tmp = format!("tmp.{}", self.int_count);
        self.int_count = self.int_count.add(1);
        Ok(tmp)
    }
    fn convert_unop(
        &self,
        op: parser::UnaryOperator,
    ) -> Result<UnaryOperator, Box<dyn error::Error>> {
        match op {
            parser::UnaryOperator::Complement => Ok(UnaryOperator::Complement),
            parser::UnaryOperator::Negate => Ok(UnaryOperator::Negate),
            _ => Err("Unexpected Unary Operator".into()),
        }
    }
    fn emit_return(
        &mut self,
        e: parser::Statement,
        out: &mut Vec<Instruction>,
    ) -> Result<(), Box<dyn error::Error>> {
        match e {
            parser::Statement::Return(v) => {
                let result = Instruction::Return {
                    val: self.emit_val(v, out)?,
                };
                out.push(result);
                Ok(())
            }
        }
    }
    fn emit_val(
        &mut self,
        e: parser::Expression,
        out: &mut Vec<Instruction>,
    ) -> Result<Val, Box<dyn error::Error>> {
        match e {
            parser::Expression::Constant(v) => Ok(Val::Constant(v)),
            parser::Expression::Unary(op, inner) => {
                let src = self.emit_val(*inner, out)?;
                let dst_name = self.make_temporary()?;
                let dst = Val::Var(dst_name);
                let tacky_op = self.convert_unop(op)?;
                out.push(Instruction::Unary {
                    operator: tacky_op,
                    src,
                    dst: dst.clone(),
                });
                Ok(dst)
            }
        }
    }
    pub fn emit_program(&mut self, p: parser::Program) -> Result<Program, Box<dyn error::Error>> {
        Ok(Program {
            function_definition: self.emit_function(p.0)?,
        })
    }
    pub fn emit_function(
        &mut self,
        function: parser::Function,
    ) -> Result<Function, Box<dyn error::Error>> {
        let statement = function.body;
        let mut instructions = vec![];
        self.emit_return(statement, &mut instructions)?;
        Ok(Function {
            identifier: function.name,
            body: instructions,
        })
    }
    pub fn emit(&mut self, ast: parser::ASTRoot) -> Result<Program, Box<dyn error::Error>> {
        Ok(self.emit_program(ast)?)
    }
}

#[cfg(test)]
mod tests {
    use crate::{parser, tacky::*};

    #[test]
    fn emits_expression_constant() {
        let result = TackyGenerator::new()
            .emit_val(parser::Expression::Constant(2), &mut vec![])
            .unwrap();
        assert_eq!(result, Val::Constant(2));
    }
    #[test]
    fn emits_nested_constant() {
        let result = TackyGenerator::new()
            .emit_val(
                parser::Expression::Unary(
                    parser::UnaryOperator::Complement,
                    Box::new(parser::Expression::Constant(2)),
                ),
                &mut vec![],
            )
            .unwrap();
        assert_eq!(result, Val::Var("tmp.0".to_owned()));
    }
    #[test]
    fn emmit_increments_tmp_val() {
        let mut tacky = TackyGenerator::new();
        let result = tacky
            .emit_val(
                parser::Expression::Unary(
                    parser::UnaryOperator::Complement,
                    Box::new(parser::Expression::Constant(2)),
                ),
                &mut vec![],
            )
            .unwrap();
        assert_eq!(result, Val::Var("tmp.0".to_owned()));
        let result = tacky
            .emit_val(
                parser::Expression::Unary(
                    parser::UnaryOperator::Complement,
                    Box::new(parser::Expression::Constant(2)),
                ),
                &mut vec![],
            )
            .unwrap();
        assert_eq!(result, Val::Var("tmp.1".to_owned()));
    }
    #[test]
    fn emmit_return() {
        let mut result: Vec<Instruction> = vec![];
        TackyGenerator::new()
            .emit_return(
                parser::Statement::Return(parser::Expression::Unary(
                    parser::UnaryOperator::Complement,
                    Box::new(parser::Expression::Constant(2)),
                )),
                &mut result,
            )
            .unwrap();
        assert!(result.contains(&Instruction::Return {
            val: Val::Var("tmp.0".to_owned())
        }));
    }
    #[test]
    fn emits_tacky() {
        let mut tacky = TackyGenerator::new();
        let result = tacky
            .emit(parser::Program(parser::Function {
                name: "test".to_string(),
                body: parser::Statement::Return(parser::Expression::Unary(
                    parser::UnaryOperator::Complement,
                    Box::new(parser::Expression::Constant(2)),
                )),
            }))
            .unwrap();
        assert_eq!(
            result,
            Program {
                function_definition: Function {
                    identifier: "test".to_string(),
                    body: vec![
                        Instruction::Unary {
                            operator: UnaryOperator::Complement,
                            src: Val::Constant(2),
                            dst: Val::Var("tmp.0".to_string())
                        },
                        Instruction::Return {
                            val: Val::Var("tmp.0".to_string())
                        }
                    ]
                }
            }
        )
    }
}
