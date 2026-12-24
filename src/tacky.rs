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
    BitwiseOR,
    BitwiseAND,
    BitwiseXOR,
    BitwiseLeftShift,
    BitwiseRightShift,
}

impl From<parser::BinaryOperator> for BinaryOperator {
    fn from(value: parser::BinaryOperator) -> Self {
        match value {
            parser::BinaryOperator::Add => BinaryOperator::Add,
            parser::BinaryOperator::Divide => BinaryOperator::Divide,
            parser::BinaryOperator::Subtract => BinaryOperator::Subtract,
            parser::BinaryOperator::Multiply => BinaryOperator::Multiply,
            parser::BinaryOperator::Remainder => BinaryOperator::Remainder,
            parser::BinaryOperator::BitwiseOR => BinaryOperator::BitwiseOR,
            parser::BinaryOperator::BitwiseAND => BinaryOperator::BitwiseAND,
            parser::BinaryOperator::BitwiseXOR => BinaryOperator::BitwiseXOR,
            parser::BinaryOperator::BitwiseLeftShift => BinaryOperator::BitwiseLeftShift,
            parser::BinaryOperator::BitwiseRightShift => BinaryOperator::BitwiseRightShift,
        }
    }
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

impl From<parser::UnaryOperator> for UnaryOperator {
    fn from(value: parser::UnaryOperator) -> Self {
        match value {
            parser::UnaryOperator::Complement => UnaryOperator::Complement,
            parser::UnaryOperator::Negate => UnaryOperator::Negate,
            parser::UnaryOperator::Decrement => UnaryOperator::Decrement,
        }
    }
}

pub type Identifier = String;

#[derive(Debug, Default)]
pub struct TackyGenerator {
    int_count: u64,
    instructions: Vec<Instruction>,
}

impl TackyGenerator {
    pub fn new() -> Self {
        TackyGenerator::default()
    }
    fn make_temporary(&mut self) -> Identifier {
        let tmp = format!("tmp.{}", self.int_count);
        self.int_count += 1;
        tmp
    }
    fn emit_statement(&mut self, e: parser::Statement) {
        match e {
            parser::Statement::Return(v) => {
                let result = Instruction::Return {
                    val: self.emit_val(v),
                };
                self.instructions.push(result);
            }
        }
    }
    fn emit_val(&mut self, e: parser::Expression) -> Val {
        match e {
            parser::Expression::Constant(v) => Val::Constant(v),
            parser::Expression::Unary(op, inner) => {
                let src = self.emit_val(*inner);
                let dst_name = self.make_temporary();
                let dst = Val::Var(dst_name);
                let tacky_op = UnaryOperator::from(op);
                self.instructions.push(Instruction::Unary {
                    operator: tacky_op,
                    src,
                    dst: dst.clone(),
                });
                dst
            }
            parser::Expression::Binary { op, left, right } => {
                let src1 = self.emit_val(*left);
                let src2 = self.emit_val(*right);
                let dst_name = self.make_temporary();
                let dst = Val::Var(dst_name);
                let operator = BinaryOperator::from(op);
                self.instructions.push(Instruction::Binary {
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
        self.emit_statement(function.body);
        Function {
            identifier: function.name,
            body: std::mem::take(&mut self.instructions),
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
        let mut tacky = TackyGenerator::new();
        let result = tacky.emit_val(parser::Expression::Constant(2));
        assert_eq!(result, Val::Constant(2));
        assert!(tacky.instructions.is_empty());
    }
    #[test]
    fn emits_unary_complement() {
        let mut tacky = TackyGenerator::new();
        let result = tacky.emit_val(parser::Expression::Unary(
            parser::UnaryOperator::Complement,
            Box::new(parser::Expression::Constant(2)),
        ));
        assert_eq!(result, Val::Var("tmp.0".to_owned()));
        assert_eq!(
            tacky.instructions,
            vec![Instruction::Unary {
                operator: UnaryOperator::Complement,
                src: Val::Constant(2),
                dst: Val::Var("tmp.0".to_owned())
            }]
        )
    }
    #[test]
    fn emmit_increments_tmp_val() {
        let mut tacky = TackyGenerator::new();
        let result = tacky.emit_val(parser::Expression::Unary(
            parser::UnaryOperator::Complement,
            Box::new(parser::Expression::Constant(2)),
        ));
        assert_eq!(result, Val::Var("tmp.0".to_owned()));
        let result = tacky.emit_val(parser::Expression::Unary(
            parser::UnaryOperator::Complement,
            Box::new(parser::Expression::Constant(2)),
        ));
        assert_eq!(result, Val::Var("tmp.1".to_owned()));
    }
    #[test]
    fn emmit_return_statement_appears_last() {
        let mut tacky = TackyGenerator::new();
        tacky.emit_statement(parser::Statement::Return(parser::Expression::Unary(
            parser::UnaryOperator::Complement,
            Box::new(parser::Expression::Constant(2)),
        )));
        assert_eq!(
            tacky.instructions,
            vec![
                Instruction::Unary {
                    operator: UnaryOperator::Complement,
                    src: Val::Constant(2),
                    dst: Val::Var("tmp.0".to_owned())
                },
                Instruction::Return {
                    val: Val::Var("tmp.0".to_owned())
                }
            ]
        );
    }
    #[test]
    fn emits_tacky() {
        let result = TackyGenerator::new().emit(parser::Program(parser::Function {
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
    #[test]
    fn emits_binary_operation() {
        let mut tacky = TackyGenerator::new();
        let result = tacky.emit_val(parser::Expression::Binary {
            op: parser::BinaryOperator::Add,
            left: Box::new(parser::Expression::Constant(1)),
            right: Box::new(parser::Expression::Constant(2)),
        });
        assert_eq!(result, Val::Var("tmp.0".to_string()));
        assert_eq!(
            tacky.instructions,
            vec![Instruction::Binary {
                operator: BinaryOperator::Add,
                src1: Val::Constant(1),
                src2: Val::Constant(2),
                dst: Val::Var("tmp.0".to_string())
            }]
        )
    }
}
