use crate::parser;

#[derive(Debug, PartialEq)]
pub struct Program {
    pub function_definition: Function,
}

#[derive(Debug, PartialEq)]
pub struct Function {
    pub identifier: Identifier,
    pub body: Vec<Instruction>,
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
    Binary {
        operator: BinaryOperator,
        src1: Val,
        src2: Val,
        dst: Val,
    },
}

#[derive(Debug, PartialEq, Clone)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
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
    Decrement,
}

pub type Identifier = String;

pub struct TackyGenerator {
    int_count: u64,
}

impl From<parser::UnaryOperator> for UnaryOperator {
    fn from(value: parser::UnaryOperator) -> Self {
        match value {
            parser::UnaryOperator::Complement => UnaryOperator::Complement,
            parser::UnaryOperator::Negate => UnaryOperator::Negate,
            parser::UnaryOperator::Decrement => UnaryOperator::Decrement,
        }
    }
}

impl From<parser::BinaryOperator> for BinaryOperator {
    fn from(value: parser::BinaryOperator) -> Self {
        match value {
            parser::BinaryOperator::Add => BinaryOperator::Add,
            parser::BinaryOperator::Divide => BinaryOperator::Divide,
            parser::BinaryOperator::Subtract => BinaryOperator::Subtract,
            parser::BinaryOperator::Multiply => BinaryOperator::Multiply,
            parser::BinaryOperator::Remainder => BinaryOperator::Remainder,
        }
    }
}

impl TackyGenerator {
    pub fn new() -> Self {
        Self { int_count: 0 }
    }
    fn make_temporary(&mut self) -> Identifier {
        let tmp = format!("tmp.{}", self.int_count);
        self.int_count += 1;
        tmp
    }
    fn emit_statement(&mut self, e: parser::Statement, out: &mut Vec<Instruction>) {
        match e {
            parser::Statement::Return(v) => {
                let result = Instruction::Return {
                    val: self.emit_val(v, out),
                };
                out.push(result);
            }
        }
    }
    fn emit_val(&mut self, e: parser::Expression, out: &mut Vec<Instruction>) -> Val {
        match e {
            parser::Expression::Constant(v) => Val::Constant(v),
            parser::Expression::Unary(op, inner) => {
                let src = self.emit_val(*inner, out);
                let dst_name = self.make_temporary();
                let dst = Val::Var(dst_name);
                let tacky_op = UnaryOperator::from(op);
                out.push(Instruction::Unary {
                    operator: tacky_op,
                    src,
                    dst: dst.clone(),
                });
                dst
            }
            parser::Expression::Binary { op, left, right } => {
                let src1 = self.emit_val(*left, out);
                let src2 = self.emit_val(*right, out);
                let dst_name = self.make_temporary();
                let dst = Val::Var(dst_name);
                let operator = BinaryOperator::from(op);
                out.push(Instruction::Binary {
                    operator,
                    src1,
                    src2,
                    dst: dst.clone(),
                });
                dst
            }
        }
    }
    pub fn emit_program(&mut self, p: parser::Program) -> Program {
        Program {
            function_definition: self.emit_function(p.0),
        }
    }
    pub fn emit_function(&mut self, function: parser::Function) -> Function {
        let statement = function.body;
        let mut instructions = vec![];
        self.emit_statement(statement, &mut instructions);
        Function {
            identifier: function.name,
            body: instructions,
        }
    }
    pub fn emit(&mut self, ast: parser::ASTRoot) -> Program {
        self.emit_program(ast)
    }
}

#[cfg(test)]
mod tests {
    use crate::{parser, tacky::*};

    #[test]
    fn emits_expression_constant() {
        let result = TackyGenerator::new().emit_val(parser::Expression::Constant(2), &mut vec![]);
        assert_eq!(result, Val::Constant(2));
    }
    #[test]
    fn emits_nested_constant() {
        let result = TackyGenerator::new().emit_val(
            parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            ),
            &mut vec![],
        );
        assert_eq!(result, Val::Var("tmp.0".to_owned()));
    }
    #[test]
    fn emmit_increments_tmp_val() {
        let mut tacky = TackyGenerator::new();
        let result = tacky.emit_val(
            parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            ),
            &mut vec![],
        );
        assert_eq!(result, Val::Var("tmp.0".to_owned()));
        let result = tacky.emit_val(
            parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            ),
            &mut vec![],
        );
        assert_eq!(result, Val::Var("tmp.1".to_owned()));
    }
    #[test]
    fn emmit_return() {
        let mut result: Vec<Instruction> = vec![];
        TackyGenerator::new().emit_statement(
            parser::Statement::Return(parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            )),
            &mut result,
        );
        assert!(result.contains(&Instruction::Return {
            val: Val::Var("tmp.0".to_owned())
        }));
    }
    #[test]
    fn emits_tacky() {
        let mut tacky = TackyGenerator::new();
        let result = tacky.emit(parser::Program(parser::Function {
            name: "test".to_string(),
            body: parser::Statement::Return(parser::Expression::Unary(
                parser::UnaryOperator::Complement,
                Box::new(parser::Expression::Constant(2)),
            )),
        }));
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
