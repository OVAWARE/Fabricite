#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/brigadier/exceptions/BuiltInExceptionProvider",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "doubleTooLow", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doubleTooHigh", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floatTooLow", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floatTooHigh", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integerTooLow", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integerTooHigh", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "longTooLow", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "longTooHigh", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "literalIncorrect", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedStartOfQuote", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedEndOfQuote", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidEscape", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidBool", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidInt", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedInt", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidLong", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedLong", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidDouble", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedDouble", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidFloat", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedFloat", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedBool", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedSymbol", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dispatcherUnknownCommand", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dispatcherUnknownArgument", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dispatcherExpectedArgumentSeparator", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dispatcherParseException", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
