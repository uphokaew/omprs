use omprs_macros::native;

// NPC API จาก open.mp C-API ($CAPI.so)
// ข้อมูลอ้างอิง: omp-capi/include/ompcapi.h → struct NPC_t { Connect }
// มีแค่ NPC_Connect เท่านั้นที่ export ใน C-API สาธารณะ

native!(NPC_Connect, name: str, script: str, -> bool);

#[doc(hidden)]
pub fn load_functions() {
    load_function!(NPC_Connect);
}
