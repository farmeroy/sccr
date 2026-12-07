use std::{fmt::Write, fs::File, path::Path};

use crate::parser;

#[derive(Debug, PartialEq)]
pub enum Operand {
    Imm(i64),
    Register,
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
pub enum AssemblerError {
    UnexpectedNode,
    FormatError(std::fmt::Error),
}

impl From<std::fmt::Error> for AssemblerError {
    fn from(value: std::fmt::Error) -> Self {
        AssemblerError::FormatError(value)
    }
}

#[derive(Debug, PartialEq)]
pub struct Program(Function);

fn gen_operand(exp: parser::Expression) -> Operand {
    match exp {
        parser::Expression::Constant(v) => Operand::Imm(v),
    }
}
fn gen_instruction(statement: parser::Statement) -> Vec<Instruction> {
    match statement {
        parser::Statement::Return(v) => {
            vec![
                Instruction::Mov {
                    src: gen_operand(v),
                    dst: Operand::Register,
                },
                Instruction::Ret,
            ]
        }
    }
}
fn gen_function(function: parser::Function) -> Function {
    Function {
        name: function.name,
        instructions: gen_instruction(function.body),
    }
}

pub fn gen_program(ast_program: parser::Program) -> Program {
    Program(gen_function(ast_program.0))
}

pub fn emit_assembly_to_file(
    ast: parser::Program,
    output_path: String,
) -> Result<String, AssemblerError> {
    let program = gen_program(ast);
    // 2. since we are on linux
    // we need to add `.section .note.GNU-stack,"",@progbits` to then end
    // traverse the assembly ast and translate
    // line breaks between instructions
    let mut contents = String::new();
    let function_definition = program.0;
    let name = function_definition.name;
    let instructions = function_definition.instructions;
    writeln!(contents, "    .globl  {}", name)?;
    writeln!(contents, "{}:", name)?;
    for instruction in &instructions {
        match instruction {
            Instruction::Mov { src: s, dst: d } => match s {
                Operand::Imm(v) => writeln!(contents, "    movl  ${},  %eax", v)?,
                _ => {
                    ();
                }
            },
            Instruction::Ret => {
                writeln!(contents, "    ret")?;
            }
        };
    }
    writeln!(contents, r#"    .section .note.GNU-stack,"",@progbits"#)?;

    Ok(contents)
}

#[cfg(test)]
mod tests {
    use std::future;

    use super::*;

    #[test]
    fn generate_instruction_from_return() {
        let res = gen_instruction(parser::Statement::Return(parser::Expression::Constant(2)));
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
        let program = parser::Program(parser::Function {
            name: "main".into(),
            body: parser::Statement::Return(parser::Expression::Constant(2)),
        });
        let result = emit_assembly_to_file(program, "test.s".into()).unwrap();
        let expected = r#"    .globl  main
main:
    movl  $2,  %eax
    ret
    .section .note.GNU-stack,"",@progbits
"#;
        assert_eq!(result, expected)
    }
}
