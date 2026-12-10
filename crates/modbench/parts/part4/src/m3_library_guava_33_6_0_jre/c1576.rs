#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1j: i64 = 0i64;
    l0j = args.get(0).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l0j;
s1j = 2147483647i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 11; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 2147483647i32;
return Ok(Value::I(s0i));
}
11 => {
s0j = l0j;
s1j = -2147483648i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 22; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = i32::MIN;
return Ok(Value::I(s0i));
}
22 => {
s0j = l0j;
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/primitives/Ints",
    super_name: "com/google/common/primitives/IntsMethodsForWeb",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkedCast", descriptor: "(J)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saturatedCast", descriptor: "(J)I", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "([II)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([IIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([I[I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "([IIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "min", descriptor: "([I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "max", descriptor: "([I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "constrainToRange", descriptor: "(III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([[I)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkNoOverflow", descriptor: "(J)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toByteArray", descriptor: "(I)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromByteArray", descriptor: "([B)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromBytes", descriptor: "(BBBB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stringConverter", descriptor: "()Lcom/google/common/base/Converter;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lcom/google/common/base/Converter<Ljava/lang/String;Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([III)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/lang/String;[I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lexicographicalComparator", descriptor: "()Ljava/util/Comparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Ljava/util/Comparator<[I>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sortDescending", descriptor: "([I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sortDescending", descriptor: "([III)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([III)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "([II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "([IIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "(Ljava/util/Collection;)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Collection<+Ljava/lang/Number;>;)[I"), annotations: &[] }, default: None },
        MethodInfo { name: "asList", descriptor: "([I)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("([I)Ljava/util/List<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tryParse", descriptor: "(Ljava/lang/String;)Ljava/lang/Integer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryParse", descriptor: "(Ljava/lang/String;I)Ljava/lang/Integer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "([IIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "([IIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(4)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_POWER_OF_TWO", descriptor: "I", is_static: true, constant: Some(Constant::Int(1073741824)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
