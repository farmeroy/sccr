use std::{
    collections::HashMap,
    error::Error,
    fmt::{Display, Write},
    ops::Not,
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

fn gen_stack_from_pseudo(
    op: Operand,
    stack: &mut HashMap<Identifier, ByteOffset>,
    next_offset: &mut ByteOffset,
) -> Operand {
    match op {
        Operand::Pseudo(v) => {
            let offset = *stack.entry(v).or_insert_with(|| {
                *next_offset -= 4;
                *next_offset
            });
            Operand::Stack(offset)
        }
        _ => op,
    }
}

fn replace_function_psuedo_registers(
    instructions: Vec<Instruction>,
) -> (Vec<Instruction>, ByteOffset) {
    let mut result = vec![];
    let mut stack: HashMap<Identifier, ByteOffset> = HashMap::new();
    let mut next_offset = 0;
    for instruction in instructions {
        match instruction {
            Instruction::Mov { src, dst } => result.push(Instruction::Mov {
                src: gen_stack_from_pseudo(src, &mut stack, &mut next_offset),
                dst: gen_stack_from_pseudo(dst, &mut stack, &mut next_offset),
            }),
            Instruction::Unary { operator, dst } => result.push(Instruction::Unary {
                operator,
                dst: gen_stack_from_pseudo(dst, &mut stack, &mut next_offset),
            }),
            _ => result.push(instruction),
        }
    }
    (result, next_offset)
}

fn allocate_stack(program: Program) -> (Program, ByteOffset) {
    let (instructions, offset) = replace_function_psuedo_registers(program.0.instructions);
    let program = Program(Function {
        name: program.0.name,
        instructions,
    });
    (program, offset)
}

fn rewrite_movs(program: Program, offset: ByteOffset) -> Program {
    let mut instructions = vec![Instruction::AllocateStack(-offset)];
    for instruction in program.0.instructions {
        match &instruction {
            Instruction::Mov { src, dst } => match (src, dst) {
                (Operand::Stack(s), Operand::Stack(d)) => {
                    instructions.push(Instruction::Mov {
                        src: Operand::Stack(*s),
                        dst: Register(Reg::R10),
                    });
                    instructions.push(Instruction::Mov {
                        src: Register(Reg::R10),
                        dst: Operand::Stack(*d),
                    });
                }
                _ => {
                    instructions.push(instruction);
                }
            },
            _ => instructions.push(instruction),
        }
    }
    let program = Program(Function {
        name: program.0.name,
        instructions,
    });
    program
}

pub fn emit_assembly_to_file(tacky: tacky::Program) -> Result<String, Box<dyn Error>> {
    let program = gen_program(tacky);
    let mut contents = String::new();
    println!("{:#?}", program);
    let (program, stack_size) = allocate_stack(program);
    let program = rewrite_movs(program, stack_size);
    println!("{:#?}", &program);

    let name = program.0.name;
    let instructions = program.0.instructions;
    writeln!(contents, "    .globl  {}", name)?;
    writeln!(contents, "{}:", name)?;
    writeln!(contents, "    pushq    %rbp")?;
    writeln!(contents, "    movq     %rsp, %rbp")?;
    for instruction in &instructions {
        match instruction {
            Instruction::Mov { src: s, dst: d } => writeln!(contents, "    movl  {},  {}", s, d)?,
            Instruction::Ret => {
                writeln!(contents, "movq     %rbp, %rsp")?;
                writeln!(contents, "popq     %rbp")?;
                writeln!(contents, "    ret")?;
            }
            Instruction::Unary { operator, dst } => {
                writeln!(contents, "    {}    {}", operator, dst)?
            }
            Instruction::AllocateStack(i) => writeln!(contents, "    subq    ${}, %rsp", i)?,
        };
    }
    // we need to add `.section .note.GNU-stack,"",@progbits` to then end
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
    #[test]
    fn emit_program_from_ast() {
        let program = tacky::Program {
            function_definition: tacky::Function {
                identifier: "main".into(),
                body: vec![tacky::Instruction::Return {
                    val: tacky::Val::Constant(2),
                }],
            },
        };
        let result = emit_assembly_to_file(program).unwrap();
        let expected = r#"    .globl  main
main:
    movl  $2,  %eax
    ret
    .section .note.GNU-stack,"",@progbits
"#;
        assert_eq!(result, expected)
    }
}
