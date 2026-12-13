use std::{
    error::Error,
    fmt::{Display, Write},
};

use crate::{assembler::Operand::Register, tacky};

#[derive(Debug, PartialEq)]
pub enum Operand {
    Imm(i64),
    Register,
}

impl Display for Operand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Operand::Imm(v) => write!(f, "${}", v),
            Register => write!(f, "%eax"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Instruction {
    Mov { src: Operand, dst: Operand },
    Ret,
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
        _ => todo!(),
    }
}
fn gen_instruction(instructions: Vec<tacky::Instruction>) -> Vec<Instruction> {
    let mut result = vec![];
    for instr in instructions {
        match instr {
            tacky::Instruction::Return { val } => {
                result.push(Instruction::Mov {
                    src: gen_operand(val),
                    dst: Operand::Register,
                });
                result.push(Instruction::Ret)
            }
            tacky::Instruction::Unary { operator, src, dst } => todo!(),
        }
    }
    return result;
}
fn gen_function(function: tacky::Function) -> Function {
    Function {
        name: function.identifier,
        instructions: gen_instruction(function.body),
    }
}

pub fn gen_program(ast_program: tacky::Program) -> Program {
    Program(gen_function(ast_program.function_definition))
}

pub fn emit_assembly_to_file(ast: tacky::Program) -> Result<String, Box<dyn Error>> {
    let program = gen_program(ast);
    let mut contents = String::new();
    let function_definition = program.0;
    let name = function_definition.name;
    let instructions = function_definition.instructions;
    writeln!(contents, "    .globl  {}", name)?;
    writeln!(contents, "{}:", name)?;
    for instruction in &instructions {
        match instruction {
            Instruction::Mov { src: s, dst: d } => writeln!(contents, "    movl  {},  {}", s, d)?,
            Instruction::Ret => {
                writeln!(contents, "    ret")?;
            }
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
        let res = gen_instruction(vec![tacky::Instruction::Return {
            val: tacky::Val::Constant(2),
        }]);
        assert_eq!(
            res,
            vec![
                Instruction::Mov {
                    src: Operand::Imm(2),
                    dst: Operand::Register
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
