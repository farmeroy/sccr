use std::{
    collections::HashMap,
    error::Error,
    fmt::{Display, Write},
};

use crate::tacky;

#[derive(Debug, PartialEq, Clone)]
pub enum Operand {
    Imm(i64),
    Register(Reg),
    Pseudo(Identifier),
    Stack(ByteOffset),
}

impl From<tacky::Val> for Operand {
    fn from(value: tacky::Val) -> Self {
        match value {
            tacky::Val::Constant(v) => Operand::Imm(v),
            tacky::Val::Var(v) => Operand::Pseudo(v),
        }
    }
}

type ByteOffset = i32;

#[derive(Debug, PartialEq, Clone)]
pub enum Reg {
    AX, // Accumulator register
    R10,
    DX, // Data Register
    R11,
    CX, // Count (32bit) Register
    CL, // Count (8bit) Register
}

impl Display for Operand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operand::Imm(v) => write!(f, "${}", v),
            Operand::Register(reg) => match reg {
                Reg::AX => write!(f, "%eax"),
                Reg::R10 => write!(f, "%r10d"),
                Reg::DX => write!(f, "%edx"),
                Reg::R11 => write!(f, "%r11d"),
                Reg::CL => write!(f, "%cl"),
                Reg::CX => write!(f, "%ecx"),
            },
            Operand::Pseudo(v) => write!(f, "{}", v),
            Operand::Stack(v) => write!(f, "{}(%rbp)", v),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum UnaryOperator {
    Not,
    Neg,
}

impl From<tacky::UnaryOperator> for UnaryOperator {
    fn from(op: tacky::UnaryOperator) -> Self {
        match op {
            tacky::UnaryOperator::Complement => UnaryOperator::Not,
            tacky::UnaryOperator::Negate => UnaryOperator::Neg,
            tacky::UnaryOperator::Decrement => todo!(),
        }
    }
}

impl Display for UnaryOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnaryOperator::Not => write!(f, "notl"),
            UnaryOperator::Neg => write!(f, "negl"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mult,
    BitwiseOR,
    BitwiseAND,
    BitwiseXOR,
    BitwiseLeftShift,
    BitwiseRightShift,
}

impl Display for BinaryOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinaryOperator::Add => write!(f, "addl"),
            BinaryOperator::Sub => write!(f, "subl"),
            BinaryOperator::Mult => write!(f, "imull"),
            BinaryOperator::BitwiseOR => write!(f, "orl"),
            BinaryOperator::BitwiseAND => write!(f, "andl"),
            BinaryOperator::BitwiseXOR => write!(f, "xorl"),
            BinaryOperator::BitwiseLeftShift => write!(f, "sall"),
            BinaryOperator::BitwiseRightShift => write!(f, "sarl"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Instruction {
    Mov {
        src: Operand,
        dst: Operand,
    },
    Ret,
    Unary {
        operator: UnaryOperator,
        dst: Operand,
    },
    Binary {
        operator: BinaryOperator,
        src: Operand,
        dst: Operand,
    },
    Idiv(Operand),
    Cdq,
    AllocateStack(i32),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Ret => write!(f, "movq\t%rbp, %rsp\n\tpopq\t%rbp\n\tret"),
            Instruction::Mov { src, dst } => write!(f, "movl\t{}, {}", src, dst),
            Instruction::Unary { operator, dst } => write!(f, "{}\t{}", operator, dst),
            Instruction::AllocateStack(i) => write!(f, "subq\t${}, %rsp", i),
            Instruction::Cdq => write!(f, "cdq"),
            Instruction::Idiv(o) => write!(f, "idivl\t{}", o),
            Instruction::Binary { operator, src, dst } => {
                write!(f, "{}\t{}, {}", operator, src, dst)
            }
        }
    }
}

pub type Identifier = String;

#[derive(Debug, PartialEq)]
pub struct Function {
    name: Identifier,
    instructions: Vec<Instruction>,
}

#[derive(Debug, PartialEq)]
pub struct Program(Function);

fn gen_instruction(instr: tacky::Instruction) -> Vec<Instruction> {
    match instr {
        tacky::Instruction::Return { val } => vec![
            Instruction::Mov {
                src: Operand::from(val),
                dst: Operand::Register(Reg::AX),
            },
            Instruction::Ret,
        ],
        tacky::Instruction::Unary { operator, src, dst } => {
            vec![
                Instruction::Mov {
                    src: Operand::from(src),
                    dst: Operand::from(dst.clone()),
                },
                Instruction::Unary {
                    operator: UnaryOperator::from(operator),
                    dst: Operand::from(dst),
                },
            ]
        }
        tacky::Instruction::Binary {
            operator,
            src1,
            src2,
            dst,
        } => match operator {
            tacky::BinaryOperator::Add => gen_binary_op(BinaryOperator::Add, src1, src2, dst),
            tacky::BinaryOperator::Subtract => gen_binary_op(BinaryOperator::Sub, src1, src2, dst),
            tacky::BinaryOperator::Multiply => gen_binary_op(BinaryOperator::Mult, src1, src2, dst),
            tacky::BinaryOperator::BitwiseOR => {
                gen_binary_op(BinaryOperator::BitwiseOR, src1, src2, dst)
            }
            tacky::BinaryOperator::BitwiseAND => {
                gen_binary_op(BinaryOperator::BitwiseAND, src1, src2, dst)
            }
            tacky::BinaryOperator::BitwiseXOR => {
                gen_binary_op(BinaryOperator::BitwiseXOR, src1, src2, dst)
            }

            tacky::BinaryOperator::Divide => gen_division(src1, src2, dst, Reg::AX),
            tacky::BinaryOperator::Remainder => gen_division(src1, src2, dst, Reg::DX),
            tacky::BinaryOperator::BitwiseLeftShift => {
                gen_binary_op(BinaryOperator::BitwiseLeftShift, src1, src2, dst)
            }
            tacky::BinaryOperator::BitwiseRightShift => {
                gen_binary_op(BinaryOperator::BitwiseRightShift, src1, src2, dst)
            }
        },
    }
}

fn gen_division(
    src1: tacky::Val,
    src2: tacky::Val,
    dst: tacky::Val,
    register: Reg,
) -> Vec<Instruction> {
    vec![
        Instruction::Mov {
            src: Operand::from(src1),
            dst: Operand::Register(Reg::AX),
        },
        Instruction::Cdq,
        Instruction::Idiv(Operand::from(src2)),
        Instruction::Mov {
            src: Operand::Register(register),
            dst: Operand::from(dst),
        },
    ]
}
fn gen_binary_op(
    operator: BinaryOperator,
    src1: tacky::Val,
    src2: tacky::Val,
    dst: tacky::Val,
) -> Vec<Instruction> {
    vec![
        Instruction::Mov {
            src: Operand::from(src1),
            dst: Operand::from(dst.clone()),
        },
        Instruction::Binary {
            operator,
            src: Operand::from(src2),
            dst: Operand::from(dst),
        },
    ]
}
fn gen_function(function: tacky::Function) -> Function {
    Function {
        name: function.identifier,
        instructions: function
            .body
            .into_iter()
            .flat_map(gen_instruction)
            .collect(),
    }
}

fn gen_program(ast_program: tacky::Program) -> Program {
    Program(gen_function(ast_program.function_definition))
}

#[derive(Default)]
struct StackSlots {
    offsets: HashMap<Identifier, ByteOffset>,
    next: ByteOffset,
}

impl StackSlots {
    fn resolve(&mut self, op: Operand) -> Operand {
        match op {
            Operand::Pseudo(v) => {
                let offset = *self.offsets.entry(v).or_insert_with(|| {
                    self.next -= 4;
                    self.next
                });
                Operand::Stack(offset)
            }
            other => other,
        }
    }
}

fn resolve_pseudo_registers(instructions: Vec<Instruction>) -> (Vec<Instruction>, ByteOffset) {
    let mut stack = StackSlots::default();
    let instructions = instructions
        .into_iter()
        .map(|instruction| match instruction {
            Instruction::Mov { src, dst } => Instruction::Mov {
                src: stack.resolve(src),
                dst: stack.resolve(dst),
            },
            Instruction::Unary { operator, dst } => Instruction::Unary {
                operator,
                dst: stack.resolve(dst),
            },
            Instruction::Idiv(op) => Instruction::Idiv(stack.resolve(op)),
            Instruction::Binary { operator, src, dst } => Instruction::Binary {
                operator,
                src: stack.resolve(src),
                dst: stack.resolve(dst),
            },
            other => other,
        })
        .collect();
    (instructions, stack.next)
}

fn allocate_stack(program: Program) -> (Program, ByteOffset) {
    let (instructions, offset) = resolve_pseudo_registers(program.0.instructions);
    let program = Program(Function {
        name: program.0.name,
        instructions,
    });
    (program, offset)
}

fn rewrite_movs(program: Program, offset: ByteOffset) -> Program {
    let mut instructions = vec![Instruction::AllocateStack(-offset)];
    for instruction in program.0.instructions {
        match instruction {
            Instruction::Mov {
                // cannot move from stack to stack
                src: Operand::Stack(s),
                dst: Operand::Stack(d),
            } => {
                // move the src to a register
                instructions.push(Instruction::Mov {
                    src: Operand::Stack(s),
                    dst: Operand::Register(Reg::R10),
                });
                instructions.push(Instruction::Mov {
                    // move from the register to a new stack
                    src: Operand::Register(Reg::R10),
                    dst: Operand::Stack(d),
                });
            }
            Instruction::Idiv(Operand::Imm(v)) => {
                instructions.push(Instruction::Mov {
                    src: Operand::Imm(v),
                    dst: Operand::Register(Reg::R10),
                });
                instructions.push(Instruction::Idiv(Operand::Register(Reg::R10)));
            }
            Instruction::Binary {
                operator: BinaryOperator::Mult,
                src,
                dst,
            } => {
                instructions.push(Instruction::Mov {
                    src: dst.clone(),
                    dst: Operand::Register(Reg::R11),
                });
                instructions.push(Instruction::Binary {
                    operator: BinaryOperator::Mult,
                    src,
                    dst: Operand::Register(Reg::R11),
                });
                instructions.push(Instruction::Mov {
                    src: Operand::Register(Reg::R11),
                    dst,
                })
            }
            Instruction::Binary {
                operator:
                    op @ (BinaryOperator::Add
                    | BinaryOperator::Sub
                    | BinaryOperator::BitwiseOR
                    | BinaryOperator::BitwiseAND
                    | BinaryOperator::BitwiseXOR),
                src,
                dst,
            } => {
                instructions.push(Instruction::Mov {
                    src,
                    dst: Operand::Register(Reg::R10),
                });
                instructions.push(Instruction::Binary {
                    operator: op,
                    src: Operand::Register(Reg::R10),
                    dst,
                })
            }
            Instruction::Binary {
                operator:
                    op @ (BinaryOperator::BitwiseLeftShift | BinaryOperator::BitwiseRightShift),
                // bitwise shifts also cannot shift from stack to stack
                src: Operand::Stack(s),
                dst: Operand::Stack(d),
            } => {
                instructions.push(Instruction::Mov {
                    src: Operand::Stack(s),
                    dst: Operand::Register(Reg::CX),
                });
                instructions.push(Instruction::Binary {
                    operator: op,
                    src: Operand::Register(Reg::CL),
                    dst: Operand::Stack(d),
                })
            }
            other => instructions.push(other),
        }
    }
    let program = Program(Function {
        name: program.0.name,
        instructions,
    });
    program
}

pub fn codegen(tacky: tacky::Program) -> Program {
    let program = gen_program(tacky);
    let (program, stack_size) = allocate_stack(program);
    rewrite_movs(program, stack_size)
}

pub fn emit(program: Program) -> Result<String, Box<dyn Error>> {
    let mut contents = String::new();
    let name = program.0.name;
    let instructions = program.0.instructions;
    writeln!(contents, "\t.globl  {}", name)?;
    writeln!(contents, "{}:", name)?;
    writeln!(contents, "\tpushq\t%rbp")?;
    writeln!(contents, "\tmovq\t%rsp, %rbp")?;
    for instruction in &instructions {
        writeln!(contents, "\t{instruction}")?;
    }
    // for linux
    writeln!(contents, r#"    .section .note.GNU-stack,"",@progbits"#)?;

    Ok(contents)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn generate_instruction_from_return() {
        let res = gen_instruction(tacky::Instruction::Return {
            val: tacky::Val::Constant(2),
        });
        assert_eq!(
            res,
            vec![
                Instruction::Mov {
                    src: Operand::Imm(2),
                    dst: Operand::Register(Reg::AX)
                },
                Instruction::Ret
            ]
        )
    }
    #[test]
    fn converts_tacky_negate() {
        let res = gen_instruction(tacky::Instruction::Unary {
            operator: tacky::UnaryOperator::Negate,
            src: tacky::Val::Constant(2),
            dst: tacky::Val::Var("tmp.0".to_string()),
        });
        assert_eq!(
            res,
            vec![
                Instruction::Mov {
                    src: Operand::Imm(2),
                    dst: Operand::Pseudo("tmp.0".to_string())
                },
                Instruction::Unary {
                    operator: UnaryOperator::Neg,
                    dst: Operand::Pseudo("tmp.0".to_string())
                }
            ]
        )
    }
    #[test]
    fn converts_tacky_add() {
        let res = gen_instruction(tacky::Instruction::Binary {
            operator: tacky::BinaryOperator::Add,
            src1: tacky::Val::Constant(1),
            src2: tacky::Val::Constant(2),
            dst: tacky::Val::Var("tmp.0".to_string()),
        });
        assert_eq!(
            res,
            vec![
                Instruction::Mov {
                    src: Operand::Imm(1),
                    dst: Operand::Pseudo("tmp.0".to_string())
                },
                Instruction::Binary {
                    operator: BinaryOperator::Add,
                    src: Operand::Imm(2),
                    dst: Operand::Pseudo("tmp.0".to_string())
                }
            ]
        )
    }
    #[test]
    fn converts_tacky_subtract() {
        let res = gen_instruction(tacky::Instruction::Binary {
            operator: tacky::BinaryOperator::Subtract,
            src1: tacky::Val::Constant(1),
            src2: tacky::Val::Constant(2),
            dst: tacky::Val::Var("tmp.0".to_string()),
        });
        assert_eq!(
            res,
            vec![
                Instruction::Mov {
                    src: Operand::Imm(1),
                    dst: Operand::Pseudo("tmp.0".to_string())
                },
                Instruction::Binary {
                    operator: BinaryOperator::Sub,
                    src: Operand::Imm(2),
                    dst: Operand::Pseudo("tmp.0".to_string())
                }
            ]
        )
    }
    #[test]
    fn converts_tacky_division() {
        let res = gen_instruction(tacky::Instruction::Binary {
            operator: tacky::BinaryOperator::Divide,
            src1: tacky::Val::Constant(1),
            src2: tacky::Val::Constant(2),
            dst: tacky::Val::Var("tmp.0".to_string()),
        });
        assert_eq!(
            res,
            vec![
                Instruction::Mov {
                    src: Operand::Imm(1),
                    dst: Operand::Register(Reg::AX)
                },
                Instruction::Cdq,
                Instruction::Idiv(Operand::Imm(2)),
                Instruction::Mov {
                    src: Operand::Register(Reg::AX),
                    dst: Operand::Pseudo("tmp.0".to_string())
                }
            ]
        );
    }
    #[test]
    fn converts_tacky_remainder() {
        let res = gen_instruction(tacky::Instruction::Binary {
            operator: tacky::BinaryOperator::Remainder,
            src1: tacky::Val::Constant(1),
            src2: tacky::Val::Constant(2),
            dst: tacky::Val::Var("tmp.0".to_string()),
        });
        assert_eq!(
            res,
            vec![
                Instruction::Mov {
                    src: Operand::Imm(1),
                    dst: Operand::Register(Reg::AX)
                },
                Instruction::Cdq,
                Instruction::Idiv(Operand::Imm(2)),
                Instruction::Mov {
                    src: Operand::Register(Reg::DX),
                    dst: Operand::Pseudo("tmp.0".to_string())
                }
            ]
        );
    }
}
