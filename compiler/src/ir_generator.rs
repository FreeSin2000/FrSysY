use koopa::ir::builder_traits::*;
use koopa::ir::*;
use koopa::back::KoopaGenerator;

use crate::ast::*;

struct KoopaBuilder<'a> {
    func_data: &'a mut FunctionData,
    current_bb: Option<BasicBlock>,
}

impl<'a> KoopaBuilder<'a> {
    fn gen_int(&mut self, value: i32) -> Value {
        self.func_data.dfg_mut().new_value().integer(value)
    }

    fn push_ret(&mut self, value: Option<Value>) {
        let ret_inst = self.func_data.dfg_mut().new_value().ret(value);
        let bb = self
            .current_bb
            .expect("Cannot push instruction without a BasicBlock");
        self.func_data
            .layout_mut()
            .bb_mut(bb)
            .insts_mut()
            .extend([ret_inst]);
    }

    fn new_block(&mut self, name: Option<String>) -> BasicBlock {
        let bb = self.func_data.dfg_mut().new_bb().basic_block(name);
        self.func_data.layout_mut().bbs_mut().extend([bb]);
        self.current_bb = Some(bb);
        bb
    }
}

pub struct KoopaTranslator;

impl KoopaTranslator {
    pub fn gen_koopa_text(&mut self, comp_unit: &CompUnit) -> String {
        let mut g = KoopaGenerator::new(Vec::new());
        let program = self.gen_comp_unit(comp_unit);
        g.generate_on(&program).unwrap();
        let text_form_ir = std::str::from_utf8(&g.writer()).unwrap().to_string();
        text_form_ir
    }
    pub fn gen_koopa_program(&mut self, comp_unit: &CompUnit) -> Program {
        self.gen_comp_unit(comp_unit)
    }
    fn gen_comp_unit(&mut self, comp_unit: &CompUnit) -> Program {
        match comp_unit {
            CompUnit::FuncDef(func_def) => {
                let mut program = Program::new();
                let name = format!("@{}", func_def.ident.lexme);
                let params = vec![];
                let ret_ty = match func_def.func_type {
                    FuncType::Int => Type::get_i32(),
                };
                let func_data = FunctionData::with_param_names(name, params, ret_ty);
                let func = program.new_func(func_data);
                let mut koopa_builder = KoopaBuilder {
                    func_data: program.func_mut(func),
                    current_bb: None,
                };
                self.gen_func_def(func_def, &mut koopa_builder);
                program
            }
        }
    }

    fn gen_func_def(&mut self, func_def: &FuncDef, koopa_builder: &mut KoopaBuilder) {
        let name = Some("%entry".into());
        koopa_builder.new_block(name);
        self.gen_block(&func_def.block, koopa_builder);
    }

    fn gen_block(&mut self, block: &Block, koopa_bulider: &mut KoopaBuilder) {
        let stmt = &block.stmt;
        self.gen_stmt(stmt, koopa_bulider);
    }

    fn gen_stmt(&mut self, stmt: &Stmt, koopa_bulider: &mut KoopaBuilder) {
        match stmt {
            Stmt::Number(number) => {
                let num = self.get_num(number);
                let num_val = koopa_bulider.gen_int(num);
                koopa_bulider.push_ret(Some(num_val));
            }
        }
    }

    fn get_num(&mut self, number: &Number) -> i32 {
        match number {
            Number::IntConst(num) => num.clone(),
        }
    }
}
