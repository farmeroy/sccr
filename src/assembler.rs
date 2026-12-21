use std::{
    collections::HashMap,
    error::Error,
    fmt::{Display, Write},
};

use crate::{assembler::Operand::Register, tacky};

#[derive(Debug, PartialEq)]
pub enum Operand {
    Imm(i64),
    Register(Reg),
    Pseudo(Identifier),
    Stack(ByteOffset),
}

type ByteOffset = i32;

#[derive(Debug, PartialEq)]
pub enum Reg {
    AX,
    R10,
}

impl Display for Operand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operand::Imm(v) => write!(f, "${}", v),
            Operand::Register(reg) => match reg {
                Reg::AX => write!(f, "%eax"),
                Reg::R10 => write!(f, "%r10d"),
            },
            Operand::Pseudo(v) => write!(f, "{}", v),
            Operand::Stack(v) => write!(f, "{}(%rbp)", v),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Operator {
    Not,
    Neg,
}

impl Display for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operator::Not => write!(f, "notl"),
            Operator::Neg => write!(f, "negl"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Instruction {
    Mov { src: Operand, dst: Operand },
    Ret,
    Unary { operator: Operator, dst: Operand },
    AllocateStack(i32),
}
impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Ret => write!(f, "movq\t%rbp, %rsp\n\tpopq\t%rbp\n\tret"),
            Instruction::Mov { src, dst } => write!(f, "movl\t{}, {}", src, dst),
            Instruction::Unary { operator, dst } => write!(f, "{}\t{}", operator, dst),
            Instruction::AllocateStack(i) => write!(f, "subq\t${}, %rsp", i),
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

fn gen_operand(exp: tacky::Val) -> Operand {
    match exp {
        tacky::Val::Constant(v) => Operand::Imm(v),
        tacky::Val::Var(v) => Operand::Pseudo(v),
    }
}
fn gen_instructions(instructions: Vec<tacky::Instruction>) -> Vec<Instruction> {
    let mut result = vec![];
    for instr in instructions {
        match instr {
            tacky::Instruction::Return { val } => {
                result.push(Instruction::Mov {
                    src: gen_operand(val),
                    dst: Operand::Register(Reg::AX),
                });
                result.push(Instruction::Ret)
            }
            tacky::Instruction::Unary { operator, src, dst } => {
                result.push(Instruction::Mov {
                    src: gen_operand(src),
                    dst: gen_operand(dst.clone()),
                });
                result.push(Instruction::Unary {
                    operator: gen_operator(operator),
                    dst: gen_operand(dst),
                })
            }
            tacky::Instruction::Binary {
                operator,
                src1,
                src2,
                dst,
            } => {
                todo!()
            }
        }
    }
    return result;
}
fn gen_operator(op: tacky::UnaryOperator) -> Operator {
    match op {
        tacky::UnaryOperator::Complement => Operator::Not,
        tacky::UnaryOperator::Negate => Operator::Neg,
        _ => todo!(),
    }
}
fn gen_function(function: tacky::Function) -> Function {
    Function {
        name: function.identifier,
        instructions: gen_instructions(function.body),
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
                src: Operand::Stack(s),
                dst: Operand::Stack(d),
            } => {
                instructions.push(Instruction::Mov {
                    src: Operand::Stack(s),
                    dst: Register(Reg::R10),
                });
                instructions.push(Instruction::Mov {
                    src: Register(Reg::R10),
                    dst: Operand::Stack(d),
                });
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
        let res = gen_instructions(vec![tacky::Instruction::Return {
            val: tacky::Val::Constant(2),
        }]);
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
}
