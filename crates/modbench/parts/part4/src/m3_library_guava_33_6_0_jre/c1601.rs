#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.invoke(Call::Static, "java/lang/Byte", "toUnsignedInt", "(B)I", &[Value::I(s0i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/primitives/UnsignedBytes",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toInt", descriptor: "(B)I", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkedCast", descriptor: "(J)B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saturatedCast", descriptor: "(J)B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "([B)B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "([B)B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(B)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(BI)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseUnsignedByte", descriptor: "(Ljava/lang/String;)B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseUnsignedByte", descriptor: "(Ljava/lang/String;I)B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/lang/String;[B)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lexicographicalComparator", descriptor: "()Ljava/util/Comparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Ljava/util/Comparator<[B>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lexicographicalComparatorJavaImpl", descriptor: "()Ljava/util/Comparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("()Ljava/util/Comparator<[B>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flip", descriptor: "(B)B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sort", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sort", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sortDescending", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sortDescending", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "MAX_POWER_OF_TWO", descriptor: "B", is_static: true, constant: Some(Constant::Int(-128)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_VALUE", descriptor: "B", is_static: true, constant: Some(Constant::Int(-1)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "UNSIGNED_MASK", descriptor: "I", is_static: true, constant: Some(Constant::Int(255)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/J2ktIncompatible;", "Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
