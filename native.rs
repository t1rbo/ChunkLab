use std::ffi::c_void;

type Object = *mut c_void;
type Env = *const *const *const c_void;

// JNI function table indices from the JNI specification.
const GET_INT_ARRAY_REGION: usize = 203;
const GET_DIRECT_BUFFER_ADDRESS: usize = 230;
const GET_ARRAY_LENGTH: usize = 171;
const GET_LONG_ARRAY_REGION: usize = 204;

#[no_mangle]
pub unsafe extern "system" fn Java_lab_Stats_visibility(env: Env, _: Object, array: Object) -> i64 {
    let length: extern "system" fn(Env, Object) -> i32 =
        std::mem::transmute((*env).add(GET_ARRAY_LENGTH).read());
    let read: extern "system" fn(Env, Object, i32, i32, *mut u64) =
        std::mem::transmute((*env).add(GET_LONG_ARRAY_REGION).read());
    let mut occupied = [0u64; 64];
    read(env, array, 0, length(env, array).min(64), occupied.as_mut_ptr());
    connectivity(occupied) as i64
}

fn visit(bits: &mut [u64; 64], index: usize) -> bool {
    let word = &mut bits[index / 64];
    let mask = 1 << (index % 64);
    let open = *word & mask == 0;
    *word |= mask;
    open
}

fn connectivity(mut occupied: [u64; 64]) -> u64 {
    let mut result = 0;
    let mut stack = [0u16; 4096];
    for seed in 0..4096 {
        if !visit(&mut occupied, seed) { continue; }
        stack[0] = seed as u16;
        let mut size = 1;
        let mut faces = 0u64;
        while size > 0 {
            size -= 1;
            let index = stack[size] as usize;
            // Minecraft packs x + 16*z + 256*y. Face order is down/up, north/south, west/east.
            for (axis, stride) in [256, 16, 1].iter().copied().enumerate() {
                let coordinate = (index / stride) & 15;
                for side in 0..2 {
                    if coordinate == side * 15 {
                        faces |= 1 << (2 * axis + side);
                    } else {
                        let next = if side == 0 { index - stride } else { index + stride };
                        if visit(&mut occupied, next) {
                            stack[size] = next as u16;
                            size += 1;
                        }
                    }
                }
            }
        }
        for face in 0..6 {
            if faces & (1 << face) != 0 { result |= faces << (face * 6); }
        }
        if result == (1 << 36) - 1 { break; }
    }
    result
}

#[no_mangle]
pub unsafe extern "system" fn Java_lab_Stats_copy(
    env: Env, _: Object, buffer: Object, offset: i32, source: Object, length: i32,
) -> u8 {
    // Java checks the buffer type, byte order, writability and bounds.
    let address: extern "system" fn(Env, Object) -> *mut i32 =
        std::mem::transmute((*env).add(GET_DIRECT_BUFFER_ADDRESS).read());
    let destination = address(env, buffer);
    if destination.is_null() {
        return 0;
    }
    let read: extern "system" fn(Env, Object, i32, i32, *mut i32) =
        std::mem::transmute((*env).add(GET_INT_ARRAY_REGION).read());
    read(env, source, 0, length, destination.add(offset as usize));
    1
}

