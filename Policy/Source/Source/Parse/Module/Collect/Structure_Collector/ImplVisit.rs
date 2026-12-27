//! # Policy::Source::Parse::Module::Collect::Structure_Collector::ImplVisit: Impl
//!
//! ## Contract
//!
//! - Leaf `Collect::Structure_Collector::ImplVisit` of
//!   `Policy::Source::Parse::Module`; the parent router contract applies.

impl<'a> Visit<'a> for Struct<'a> {
	/// Records named, default and namespace imports with their type-only flag.
	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		if let Some(Source) =
			It.source.value.as_str().map(|Each| Each.to_string())
		{
			let Type_Only = matches!(
				It.import_kind,
				Syntactic::TypeScript::Oxc::Ast::ast::ImportOrExportKind::Type
			);

			if let Some(Specifiers) = &It.specifiers {
				for Specifier in Specifiers {
					match Specifier {
						ImportDeclarationSpecifier::ImportSpecifier(Spec) => {


							let Spec_Type_Only = Type_Only
								|| matches!(
									Spec.import_kind,

									Syntactic::TypeScript::Oxc::Ast::ast::ImportOrExportKind::Type
								);

							self.Module.Imports.insert(
								Spec.local.name.to_string(),

								Import {
									Source: Source.clone(),

									Imported: Module_Export_Name(&Spec.imported),

									Namespace: false,

									Type_Only: Spec_Type_Only,
								},
							);
						},

						ImportDeclarationSpecifier::ImportDefaultSpecifier(Spec) => {

							self.Module.Imports.insert(
								Spec.local.name.to_string(),

								Import {
									Source: Source.clone(),

									Imported: "default".to_string(),

									Namespace: false,

									Type_Only,
								},
							);
						},

						ImportDeclarationSpecifier::ImportNamespaceSpecifier(Spec) => {

							self.Module.Imports.insert(
								Spec.local.name.to_string(),

								Import {
									Source: Source.clone(),

									Imported: "*".to_string(),

									Namespace: true,

									Type_Only,
								},
							);
						},
					}
				}
			}
		}

		walk::walk_import_declaration(self, It);
	}

	/// Records an interface's extended type names.
	fn visit_ts_interface_declaration(
		&mut self,

		It:&TSInterfaceDeclaration<'a>,
	) {
		let mut Extends = Vec::new();

		for Heritage in &It.extends {
			if let Some(Name) = Type_Name(&Heritage.type_name) {
				Extends.push(Name);
			}
		}

		self.Module.Interfaces.insert(It.id.name.to_string(), Extends);

		walk::walk_ts_interface_declaration(self, It);
	}

	/// Records top-level function declarations and walks nested functions.
	fn visit_function(&mut self, It:&Oxc_Function<'a>, Flags:ScopeFlags) {
		if It.r#type == FunctionType::FunctionDeclaration {
			if let Some(ID) = &It.id {
				if let Some(Body) = &It.body {
					let Name = ID.name.to_string();

					let Function = Collect_Function_Body(
						&Name,
						None,
						&It.params.items,
						Some(Body),
						None,
						It.r#async,
						It.span.start,
						self.Text,
					);

					self.Module.Functions.insert(Name, Function);
				}
			}
		}

		walk::walk_function(self, It, Flags);
	}

	/// Pushes a named class and records it before walking its body.
	fn visit_class(&mut self, It:&Oxc_Class<'a>) {
		let Name =
			It.id.as_ref().map(|ID| ID.name.to_string()).unwrap_or_default();

		if Name.is_empty() {
			walk::walk_class(self, It);

			return;
		}

		self.Module.Classes.entry(Name.clone()).or_default().Name =
			Name.clone();

		self.Class_Stack.push(Name);

		walk::walk_class(self, It);

		self.Class_Stack.pop();
	}

	/// Records class methods and folds constructor proxy/field facts into the
	/// class.
	fn visit_method_definition(&mut self, It:&MethodDefinition<'a>) {
		let Some(Class_Name) = self.Class_Stack.last().cloned() else {
			walk::walk_method_definition(self, It);

			return;
		};

		let Some(Method_Name) = crate::Key_Name::Fn(&It.key) else {
			walk::walk_method_definition(self, It);

			return;
		};

		let Some(Body) = &It.value.body else {
			walk::walk_method_definition(self, It);

			return;
		};

		let Function = Collect_Function_Body(
			&Method_Name,
			Some(Class_Name.clone()),
			&It.value.params.items,
			Some(Body),
			None,
			It.value.r#async,
			It.value.span.start,
			self.Text,
		);

		if Method_Name == "constructor" {
			let Entry =
				self.Module.Classes.entry(Class_Name.clone()).or_default();

			Entry.Name = Class_Name.clone();

			for (Key, Value) in &Function.Proxy_Bindings {
				Entry.Proxy_Bindings.insert(Key.clone(), Value.clone());
			}

			for (Key, Value) in &Function.Var_Types {
				if !Entry.Field_Types.contains_key(Key) {
					if let Var_Init::Type(Type) = Value {
						Entry.Field_Types.insert(Key.clone(), Type.clone());
					}
				}
			}
		} else {
			let Entry =
				self.Module.Classes.entry(Class_Name.clone()).or_default();

			Entry.Name = Class_Name;

			Entry.Methods.insert(Method_Name, Function);
		}

		walk::walk_method_definition(self, It);
	}

	/// Records a class field's simple type annotation.
	fn visit_property_definition(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::PropertyDefinition<'a>,
	) {
		if let Some(Class_Name) = self.Class_Stack.last().cloned() {
			if let Some(Field_Name) = crate::Key_Name::Fn(&It.key) {
				if let Some(Annotation) = &It.type_annotation {
					if let Some(Type) =
						Simple_Type_Name(&Annotation.type_annotation)
					{
						let Entry = self
							.Module
							.Classes
							.entry(Class_Name.clone())
							.or_default();

						Entry.Name = Class_Name;

						Entry.Field_Types.insert(Field_Name, Type);
					}
				}
			}
		}

		walk::walk_property_definition(self, It);
	}

	/// Records namespace objects, const strings, proxy bindings and variable
	/// initializer shapes.
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(ID) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		let Name = ID.name.to_string();

		if let Some(Namespace) =
			It.type_annotation.as_deref().and_then(|Annotation| {
				if let TSType::TSTypeQuery(Query) = &Annotation.type_annotation
				{
					Type_Query_Name(Query)
				} else {
					None
				}
			}) {
			if let Some(Expression::ObjectExpression(Object)) = &It.init {
				let Methods = Collect_Namespace_Object(Object, self.Text);

				self.Module.Namespaces.insert(Namespace, Methods);
			}
		}

		if let Some(Init) = &It.init {
			if let Expression::StringLiteral(Literal) = Init {
				if let Some(Value) = Literal.value.as_str() {
					self.Module
						.Const_Strings
						.insert(Name.clone(), Value.to_string());
				}
			}

			if let Some(Key) = Proxy_Key_From_Expression(Init) {
				self.Module.Proxy_Bindings.insert(Name.clone(), Key);
			}

			if let Some(Inferred) = Infer_Var_Init(Init) {
				self.Module.Vars.insert(Name.clone(), Inferred);
			} else if let Some(Annotation) = &It.type_annotation {
				if let Some(Type) =
					Simple_Type_Name(&Annotation.type_annotation)
				{
					self.Module.Vars.insert(Name.clone(), Var_Init::Type(Type));
				}
			}
		} else if let Some(Annotation) = &It.type_annotation {
			if let Some(Type) = Simple_Type_Name(&Annotation.type_annotation) {
				self.Module.Vars.insert(Name.clone(), Var_Init::Type(Type));
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	ArrowFunctionBody,
	ArrowFunctionExpression,
	AssignmentTarget,
	BindingPattern,
	CallExpression,
	Class as Oxc_Class,
	ClassElement,
	Expression,
	FormalParameter,
	Function as Oxc_Function,
	FunctionBody,
	FunctionType,
	ImportDeclaration,
	ImportDeclarationSpecifier,
	MethodDefinition,
	ObjectExpression,
	ObjectMethodKind,
	ObjectPropertyKind,
	Program,
	PropertyKey,
	Statement,
	TSInterfaceDeclaration,
	TSType,
	TSTypeName,
	TSTypeQuery,
	TSTypeQueryExprName,
	VariableDeclarator,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;
use Syntactic::TypeScript::Oxc::Syntax::scope::ScopeFlags;
use Schema::Schema::Protocol::Signature::Type_Name::Fn as Type_Name;

use crate::Source::Parse::Module::{
	Collect::{
		Command_Collector::Struct as Command_Collector,
		Facts::Struct as Facts,
		Facts_Collector::Struct as Facts_Collector,
		Function_Collector::Struct as Function_Collector,
		Structure_Collector::Struct as Structure_Collector,
	},
	Data::{
		Call::Struct as Call,
		Class::Struct as Class,
		Command_Handler::Enum as Command_Handler,
		Command_Registration::Struct as Command_Registration,
		Function::Struct as Function,
		Import::Struct as Import,
		Module::Struct as Module,
		Var_Init::Enum as Var_Init,
	},
	Expression::{
		Argument_Expression::Fn as Argument_Expression,
		Assignment_Target_Chain::Fn as Assignment_Target_Chain,
		Callee_Target::Fn as Callee_Target,
		Infer_Var_Init::Fn as Infer_Var_Init,
		New_Class_From_Expression::Fn as New_Class_From_Expression,
		Proxy_Key_From_Expression::Fn as Proxy_Key_From_Expression,
		Simple_Type_Name::Fn as Simple_Type_Name,
		Unwrap_Expression::Fn as Unwrap_Expression,
	},
	Extract::{
		Collect_Arrow_Function::Fn as Collect_Arrow_Function,
		Collect_Expression_Function::Fn as Collect_Expression_Function,
		Collect_Function_Body::Fn as Collect_Function_Body,
		Collect_Namespace_Object::Fn as Collect_Namespace_Object,
		Compute_Return_Used::Fn as Compute_Return_Used,
		Facts_Of_Expression::Fn as Facts_Of_Expression,
		Module_Export_Name::Fn as Module_Export_Name,
		Param_Name::Fn as Param_Name,
		Service_Accessor_Interface::Fn as Service_Accessor_Interface,
		Service_Accessor_Target::Fn as Service_Accessor_Target,
		Type_Query_Name::Fn as Type_Query_Name,
	},
	Parse::{
		Parse::Fn as Parse,
		Parse_Commands::Fn as Parse_Commands,
		Parse_Module_Program::Fn as Parse_Module_Program,
		Parse_Protocol::Fn as Parse_Protocol,
	},
};
use super::Struct;
