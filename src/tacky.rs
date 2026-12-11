use std::{error, ops::Add, os::unix::process};

use crate::parser;

#[derive(Debug, PartialEq)]
pub struct Function {
    identifier: Identifier,
    body: Vec<Instruction>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Instruction {
    Return(InstrReturn),
    Unary {
        operator: UnaryOperator,
        src: Val,
        /// The dst of a unary operation must be a temporary variable
        dst: Val,
    },
}

#[derive(Debug, PartialEq, Clone)]
pub struct InstrReturn {
    val: Val,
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
    instructions: Vec<Instruction>,
    int_count: u64,
}

impl TackyGenerator {
    pub fn new() -> Self {
        Self {
            instructions: vec![],
            int_count: 0,
        }
    }
    pub fn return_instructions(&self) -> Vec<Instruction> {
        self.instructions.to_vec()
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
    fn emit_return(&mut self, e: parser::Statement) -> Result<InstrReturn, Box<dyn error::Error>> {
        match e {
            parser::Statement::Return(v) => {
                let result = InstrReturn {
                    val: self.emit_val(v)?,
                };
                self.instructions.push(Instruction::Return(result.clone()));
                Ok(result)
            }
        }
    }
    fn emit_val(&mut self, e: parser::Expression) -> Result<Val, Box<dyn error::Error>> {
        match e {
            parser::Expression::Constant(v) => Ok(Val::Constant(v)),
            parser::Expression::Unary(op, inner) => {
                let src = self.emit_val(*inner)?;
                let dst_name = self.make_temporary()?;
                let dst = Val::Var(dst_name);
                let tacky_op = self.convert_unop(op)?;
                self.instructions.push(Instruction::Unary {
                    operator: tacky_op,
                    src,
                    dst: dst.clone(),
                });
                Ok(dst)
            }
        }
    }
    pub fn emit(&mut self, ast: parser::ASTRoot) -> Result<(), Box<dyn error::Error>> {
        let function = ast.0;
        let statement = function.body;
        self.emit_return(statement)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::{parser, tacky::*};

    #[test]
    fn emits_expression_constant() {
        let result = TackyGenerator::new()
            .emit_val(parser::Expression::Constant(2))
            .unwrap();
        assert_eq!(result, Val::Constant(2));
    }
    #[test]
    fn emits_nested_constant() {
        let result = TackyGenerator::new()
            .emit_val(parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            ))
            .unwrap();
        assert_eq!(result, Val::Var("tmp.0".to_owned()));
    }
    #[test]
    fn emmit_increments_tmp_val() {
        let mut tacky = TackyGenerator::new();
        let result = tacky
            .emit_val(parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            ))
            .unwrap();
        assert_eq!(result, Val::Var("tmp.0".to_owned()));
        let result = tacky
            .emit_val(parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            ))
            .unwrap();
        assert_eq!(result, Val::Var("tmp.1".to_owned()));
    }
    #[test]
    fn emmit_return() {
        let result = TackyGenerator::new()
            .emit_return(parser::Statement::Return(parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            )))
            .unwrap();
        assert_eq!(
            result,
            InstrReturn {
                val: Val::Var("tmp.0".to_owned())
            }
        );
    }
    #[test]
    fn emits_tacky() {
        let mut tacky = TackyGenerator::new();
        tacky
            .emit(parser::Program(parser::Function {
                name: "test".to_string(),
                body: parser::Statement::Return(parser::Expression::Unary(
                    parser::UnaryOperator::Complement,
                    Box::new(parser::Expression::Constant(2)),
                )),
            }))
            .unwrap();
        assert_eq!(
            tacky.instructions,
            vec![
                Instruction::Unary {
                    operator: UnaryOperator::Complement,
                    src: Val::Constant(2),
                    dst: Val::Var("tmp.0".to_string())
                },
                Instruction::Return(InstrReturn {
                    val: Val::Var("tmp.0".to_string())
                })
            ]
        )
    }
}
