use crate::locate::Game;
use crate::mem::{ptr_ok, read, read_bytes};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::time::Duration;

const CASH: u32 = 0x7C40_7083;
const SLOT: u32 = 0xF824_8DC6;
const STOCK: i64 = 20_000;
const RAISED: i64 = 0x7FFF_FFFF;
const FILL_FREE: u32 = 1_000_000;

static RAISED_AT: AtomicU64 = AtomicU64::new(0);
static NEXT: AtomicU64 = AtomicU64::new(0);

fn find_entry(table: &[u8], slot: u32) -> Option<usize> {
    table
        .as_chunks::<16>()
        .0
        .iter()
        .position(|e| u32::from_le_bytes(e[8..12].try_into().unwrap()) == slot)
}

pub fn fill_amount() -> u32 {
    if RAISED_AT.load(Ordering::Relaxed) != 0 {
        FILL_FREE
    } else {
        STOCK as u32
    }
}

fn entry_at(g: &Game) -> Option<u64> {
    let (db_p, def_f) = (
        g.base + g.build.offsets.item_db,
        g.base + g.build.offsets.item_def,
    );
    let def = crate::gamethread::call(move || unsafe {
        let db = read::<u64>(db_p).filter(|&d| ptr_ok(d))?;
        let f: unsafe extern "system" fn(u64, u32) -> u64 = std::mem::transmute(def_f);
        Some(f(db, CASH))
    })??;
    let table = read::<u64>(def + 0x40).filter(|&t| ptr_ok(t))?;
    let n = read::<u16>(def + 0x48)? as usize;
    let i = find_entry(&read_bytes(table, n * 16)?, SLOT)?;
    Some(table + i as u64 * 16)
}

fn put(at: u64, from: &[i64], to: i64) -> bool {
    let ok =
        read::<i64>(at).is_some_and(|v| from.contains(&v)) && read::<u32>(at + 8) == Some(SLOT);
    if ok {
        unsafe { (at as *mut i64).write_unaligned(to) };
    }
    ok
}

pub fn tick(g: &Game) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    if now < NEXT.load(Ordering::Relaxed) {
        return;
    }
    NEXT.store(now + 1000, Ordering::Relaxed);
    let want = crate::toggles::is_on(crate::toggles::WALLET);
    let had = RAISED_AT.load(Ordering::Relaxed);
    if !want && had == 0 {
        return;
    }
    if !want {
        restore();
        return;
    }
    let Some(at) = entry_at(g) else {
        if had == 0 {
            crate::log!("wallet: cash entry not found, cap left alone");
        }
        return;
    };
    if put(at, &[STOCK, RAISED], RAISED) {
        if had != at {
            crate::log!("wallet: cap lifted at {at:#x}");
        }
        RAISED_AT.store(at, Ordering::Relaxed);
    } else if had == 0 {
        crate::log!("wallet: unexpected entry at {at:#x}, cap left alone");
    }
}

pub fn restore() {
    let at = RAISED_AT.swap(0, Ordering::Relaxed);
    if at != 0 {
        let ok = put(at, &[RAISED, STOCK], STOCK);
        crate::log!(
            "wallet: cap restored ({})",
            if ok { "ok" } else { "entry gone" }
        );
    }
}

const CHARACTER_SLOTS: [u32; 2] = [0xDEA7_1BFA, 0xD07C_7F8D];
const BANKS: u32 = 0x33D9_3B8C;
const ACCOUNT: u32 = 0x00FC_0216;
const BANK_SLOT: u32 = 0x9E5F_7B71;
// The game's own balance getters: `int64 ()` out of a global each (Kerosene's `wallet.cpp`, `guardedBalance`).
const CASH_BALANCE: u64 = 0x00B7_C9E0;
const BANK_BALANCE: u64 = 0x00B7_C910;
const STASH_BALANCE: u64 = 0x00B7_C990;

pub static BALANCES: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn balance(g: &Game, rva: u64) -> Option<i64> {
    crate::foreign::guarded(|| unsafe {
        std::mem::transmute::<u64, unsafe extern "system" fn() -> i64>(g.base + rva)()
    })
}

fn character_of(all: &[crate::garage::Item], mut p: u64) -> Option<usize> {
    for _ in 0..8 {
        let it = all.iter().find(|i| i.ptr == p)?;
        if let Some(k) = CHARACTER_SLOTS.iter().position(|&s| s == it.slot) {
            return Some(k);
        }
        p = it.parent;
    }
    None
}

fn bank_stacks(all: &[crate::garage::Item]) -> Vec<(u64, i64)> {
    let hash_of = |p: u64| all.iter().find(|i| i.ptr == p).map_or(0, |i| i.hash);
    let accts: Vec<u64> = all
        .iter()
        .filter(|i| i.hash == ACCOUNT && hash_of(i.parent) == BANKS)
        .map(|i| i.ptr)
        .collect();
    all.iter()
        .filter(|i| i.hash == CASH && i.slot == BANK_SLOT && accts.contains(&i.parent))
        .map(|i| (i.ptr, read::<i64>(i.ptr + 0x18).unwrap_or(0)))
        .collect()
}

pub fn refresh(g: &Game) {
    // The inventory walk is what tells the two leads' wallets apart, but it needs the game thread and has nothing to
    // walk when a character has no cash item — and when it came back empty the row sat on "reading..." for good.
    let all = match crate::game::player_ped(g) {
        Ok(ped) => crate::garage::items(g, ped),
        Err(_) => Vec::new(),
    };
    if !all.is_empty() {
        let mut cash = [0i64; 2];
        for i in all.iter().filter(|i| i.hash == CASH && i.slot == SLOT) {
            if let Some(k) = character_of(&all, i.parent) {
                cash[k] += read::<i64>(i.ptr + 0x18).unwrap_or(0);
            }
        }
        let bank: i64 = bank_stacks(&all).iter().map(|x| x.1).sum();
        *BALANCES.lock().unwrap() = format!("cash ${} / ${}, bank ${bank}", cash[0], cash[1]);
        return;
    }
    // Nothing to walk: the game's own getters still answer, so the row says what the game says instead of "reading...".
    let (Some(cash), Some(bank)) = (balance(g, CASH_BALANCE), balance(g, BANK_BALANCE)) else {
        crate::log!("wallet: failed to read the balances (no items to walk and the game's getters faulted)");
        return;
    };
    *BALANCES.lock().unwrap() = match balance(g, STASH_BALANCE) {
        Some(stash) if stash != 0 => format!("cash ${cash}, bank ${bank}, stash ${stash}"),
        _ => format!("cash ${cash}, bank ${bank}"),
    };
}

pub fn empty_bank(g: &Game) -> String {
    let Ok(ped) = crate::game::player_ped(g) else {
        return "no player".into();
    };
    let stacks = bank_stacks(&crate::garage::items(g, ped));
    if stacks.is_empty() {
        return "the bank is already empty".into();
    }
    let total: i64 = stacks.iter().map(|x| x.1).sum();
    let failed = stacks
        .iter()
        .filter(|s| crate::garage::remove_item(g, ped, s.0).is_err())
        .count();
    std::thread::sleep(std::time::Duration::from_millis(500));
    refresh(g);
    crate::log!("wallet: bank emptied (${total}, {failed} stacks refused)");
    if failed == 0 {
        format!("bank emptied (${total} gone)")
    } else {
        format!("{failed} of {} bank stacks refused", stacks.len())
    }
}

// ---- BuckMe paid in through the game's own transaction (0.12.0, issue #53) -------------------------------------
// Writing the bank stack's number only changes what the game shows: while that and the real balance differ the game
// refuses every bank transaction until a reload. Add / Set BuckMe pay the difference in as a deposit, with the same
// steps the game's own wallet payment takes (`0x02EC47E0`) but with the bank's currency definition given to the slot
// search. Ported from Kerosene `wallet.cpp` (`guardedBankPay`, `creditBank`, `topUpBank`).
pub const BUCKME_CAP: i64 = 999_999_999;
const MONEY_ITEM: u32 = 0x7C40_7083;
const BANK_BUCKET: u32 = 0x545A_A73A; // bucket hash for bank (VISE's PATHSET_PLAYER_CURRENCY_BANK)
const READY_RVA: u64 = 0x0012_9270;
const CURRENCY_DEF_RVA: u64 = 0x0333_8D40;
const NO_TRANSACTION_RVA: u64 = 0x0AB3_CD80;
const NEW_TRANSACTION_RVA: u64 = 0x02EC_2410;
const FIND_SLOTS_RVA: u64 = 0x008F_8C70;
const MAKE_CHANGE_RVA: u64 = 0x02EB_A520;
const ADD_CHANGE_RVA: u64 = 0x015A_4F20;
const FREE_CHANGE_RVA: u64 = 0x00BF_E920;
const COMMIT_RVA: u64 = 0x00DA_ABA0;
const FREE_RVA: u64 = 0x04D9_C130;
const NO_ITEM_ID_RVA: u64 = 0x0ABB_6900;
const TX_CHANGES_OFF: usize = 0x16C;
const QUERY_OFF: u64 = 0x198;
const PAY_REASON: u32 = 0xBC94_03C8;
const SLOT_SIZE: usize = 0x38;

struct Sig {
    rva: u64,
    bytes: [u8; 12],
}

const BANK_PAY_SIGS: [Sig; 7] = [
    Sig {
        rva: NEW_TRANSACTION_RVA,
        bytes: [0x48, 0x83, 0xEC, 0x28, 0x89, 0xD0, 0x48, 0x8D, 0x54, 0x24, 0x27, 0x44],
    },
    Sig {
        rva: FIND_SLOTS_RVA,
        bytes: [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81],
    },
    Sig {
        rva: MAKE_CHANGE_RVA,
        bytes: [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x48],
    },
    Sig {
        rva: ADD_CHANGE_RVA,
        bytes: [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0x18, 0x02, 0x00, 0x00],
    },
    Sig {
        rva: FREE_CHANGE_RVA,
        bytes: [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48],
    },
    Sig {
        rva: COMMIT_RVA,
        bytes: [0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xD6, 0x49, 0x8B],
    },
    Sig {
        rva: FREE_RVA,
        bytes: [0xE9, 0x1B, 0x00, 0x00, 0x00, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC],
    },
];

#[repr(C, align(16))]
struct SlotList {
    capacity: u32,
    count: u32,
    data: *mut u8,
    own: [u8; 4 * SLOT_SIZE],
}

#[repr(align(16))]
struct Change([u8; 0x200]);

#[repr(align(16))]
struct ItemId([u8; 16]);

static BANK_SUPPORT: AtomicU8 = AtomicU8::new(0); // 0 unchecked, 1 usable, 2 not usable
static PAY_FAULTED: AtomicBool = AtomicBool::new(false);

fn signatures_ok(mut peek: impl FnMut(u64) -> Option<[u8; 12]>) -> Result<(), u64> {
    for sig in &BANK_PAY_SIGS {
        if peek(sig.rva) != Some(sig.bytes) {
            return Err(sig.rva);
        }
    }
    Ok(())
}

fn bank_supported(g: &Game) -> bool {
    match BANK_SUPPORT.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => match signatures_ok(|rva| read_bytes(g.base + rva, 12)?.try_into().ok()) {
            Ok(()) => {
                BANK_SUPPORT.store(1, Ordering::Relaxed);
                true
            }
            Err(rva) => {
                crate::log!("wallet: paying into BuckMe is off: the bytes at RVA {rva:08X} don't match");
                BANK_SUPPORT.store(2, Ordering::Relaxed);
                false
            }
        },
    }
}

fn faulted(where_: &str) -> String {
    PAY_FAULTED.store(true, Ordering::Relaxed);
    crate::log!("wallet: {where_} faulted; cash editing is off for this session");
    crate::lang::tr("the game code faulted; cash editing is off until you restart").into()
}

fn money(v: i64) -> String {
    let digits = v.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("${out}")
}

/// Your story character's inventory, as the game files it: `(id, storage, query)`. A transformed character has no
/// wallet of its own to pay into.
fn story_purse(g: &Game) -> Result<(u32, u64, u64), String> {
    if PAY_FAULTED.load(Ordering::Relaxed) {
        return Err(crate::lang::tr("the game code faulted; cash editing is off until you restart").into());
    }
    if !bank_supported(g) {
        return Err(crate::lang::tr("the game's payment code isn't the expected one").into());
    }
    if crate::swap::is_borrowed() {
        return Err(crate::lang::tr("this character has no wallet of its own").into());
    }
    let Ok(ped) = crate::game::player_ped(g) else {
        return Err(crate::lang::tr("no player character right now").into());
    };
    let (Some(id), Some(storage), Some(query)) = (
        read::<u32>(ped + 0x0C),
        read::<u64>(ped + 0x10),
        read::<u64>(ped + QUERY_OFF),
    ) else {
        return Err(crate::lang::tr("the inventory isn't ready yet").into());
    };
    if !ptr_ok(query) {
        return Err(crate::lang::tr("the inventory isn't ready yet").into());
    }
    Ok((id, storage, query))
}

/// The game's transaction with the bank's slots: `(code, fits)`. 0 taken, 1 inventory not ready, 2 refused (no
/// transaction made), 3 fault, 4 the account is full.
fn guarded_bank_pay(g: &Game, id: u32, storage: u64, query: u64, amount: i64) -> (i32, i64) {
    let base = g.base;
    let result = crate::foreign::guarded(|| unsafe {
        let ready: unsafe extern "system" fn(u32, u64) -> u32 = std::mem::transmute(base + READY_RVA);
        if ready(id, storage) == 0 {
            return (1, 0i64);
        }
        let def_of: unsafe extern "system" fn(u32) -> u64 =
            std::mem::transmute(base + CURRENCY_DEF_RVA);
        let def = def_of(BANK_BUCKET);
        if def == 0 {
            return (2, 0i64);
        }
        let none = read::<u32>(base + NO_TRANSACTION_RVA).unwrap_or(0);
        let mut transaction = none;
        let new_tx: unsafe extern "system" fn(u64, u32, u8, u32) -> u64 =
            std::mem::transmute(base + NEW_TRANSACTION_RVA);
        let mut tx = new_tx(query, PAY_REASON, 0, 0);
        if tx == 0 {
            return (2, 0i64);
        }
        let mut slots = SlotList {
            capacity: 4,
            count: 0,
            data: std::ptr::null_mut(),
            own: [0u8; 4 * SLOT_SIZE],
        };
        let own = slots.own.as_mut_ptr();
        slots.data = own;
        let find: unsafe extern "system" fn(u64, u32, i64, *mut SlotList, u64, u64) -> u8 =
            std::mem::transmute(base + FIND_SLOTS_RVA);
        let found = find(query, MONEY_ITEM, amount, &mut slots, def, 0) != 0;
        let make: unsafe extern "system" fn(
            *mut u8,
            u32,
            i64,
            *const u8,
            u32,
            u8,
            u32,
            *const u8,
            u64,
            u8,
        ) = std::mem::transmute(base + MAKE_CHANGE_RVA);
        let add: unsafe extern "system" fn(u64, *mut u8, u8) =
            std::mem::transmute(base + ADD_CHANGE_RVA);
        let free_change: unsafe extern "system" fn(*mut u8) =
            std::mem::transmute(base + FREE_CHANGE_RVA);
        let mut fits = 0i64;
        if found && !slots.data.is_null() {
            for k in 0..(slots.count.min(64) as usize) {
                let slot = slots.data.add(k * SLOT_SIZE);
                let slot_id = *(slot.add(0x30) as *const u32);
                let part = *(slot.add(0x20) as *const i64);
                if slot_id == 0
                    || *(slot as *const u64) == 0
                    || *(slot.add(8) as *const u64) == 0
                    || part <= 0
                {
                    continue;
                }
                let mut change = Change([0u8; 0x200]);
                let mut item_id = ItemId([0u8; 16]);
                if let Some(raw) = read::<[u8; 16]>(base + NO_ITEM_ID_RVA) {
                    item_id.0 = raw;
                }
                make(
                    change.0.as_mut_ptr(),
                    MONEY_ITEM,
                    part,
                    slot,
                    slot_id,
                    0,
                    PAY_REASON,
                    item_id.0.as_ptr(),
                    0,
                    1,
                );
                add(tx, change.0.as_mut_ptr(), 0);
                free_change(change.0.as_mut_ptr());
                fits += part;
            }
        }
        let changes = *((tx + TX_CHANGES_OFF as u64) as *const u32);
        if changes != 0 {
            let commit: unsafe extern "system" fn(u64, *mut u32, *mut u64) =
                std::mem::transmute(base + COMMIT_RVA);
            commit(query, &mut transaction, &mut tx);
        } else {
            let vtable = *(tx as *const *const usize);
            let delete: unsafe extern "system" fn(u64, u32) =
                std::mem::transmute(*vtable.add(3));
            delete(tx, 1);
        }
        if !slots.data.is_null() && slots.data != own {
            let free: unsafe extern "system" fn(*mut u8) = std::mem::transmute(base + FREE_RVA);
            free(slots.data);
        }
        if transaction != none {
            (0, fits)
        } else if found && slots.count != 0 && fits == 0 {
            (4, fits)
        } else {
            (2, fits)
        }
    });
    result.unwrap_or((3, 0))
}

/// The bank balance as the game counts it (every bank stack), from the game's own getter.
pub fn bank_balance(g: &Game) -> Option<i64> {
    balance(g, BANK_BALANCE)
}

/// Pay `amount` into your story character's BuckMe account through the game's own transaction, as a deposit, so the
/// money can be spent, withdrawn and moved to family savings. Returns `(before, after)`.
pub fn credit_bank(g: &Game, amount: i64) -> Result<(i64, i64), String> {
    if amount < 1 {
        return Err(crate::lang::tr("that amount can't be applied (it has to leave at least $1)").into());
    }
    let (id, storage, query) = story_purse(g)?;
    let Some(before) = balance(g, BANK_BALANCE) else {
        return Err(faulted("the balance getter"));
    };
    if before >= BUCKME_CAP {
        return Err(crate::lang::format_text(
            "BuckMe is already at {0}",
            &[&money(BUCKME_CAP)],
        ));
    }
    let pay = amount.min(BUCKME_CAP - before);
    let (paid, fits) = guarded_bank_pay(g, id, storage, query, pay);
    crate::log!(
        "wallet: BuckMe {before}: paying in {pay}, the account takes {fits}: {}",
        match paid {
            0 => "taken",
            1 => "not ready",
            2 => "refused",
            3 => "fault",
            _ => "full",
        }
    );
    match paid {
        3 => return Err(faulted("the BuckMe payment")),
        1 => return Err(crate::lang::tr("the inventory isn't ready yet").into()),
        2 => return Err(crate::lang::tr("the game didn't take the payment").into()),
        4 => {
            return Err(crate::lang::tr(
                "the account is full for now (the game's limit for it grows with the story)",
            )
            .into());
        }
        _ => {}
    }
    for i in 0..30 {
        std::thread::sleep(Duration::from_millis(100));
        let Some(v) = balance(g, BANK_BALANCE) else {
            return Err(faulted("the balance getter"));
        };
        if v > before {
            crate::log!("wallet: BuckMe {before} -> {v} after {} ms", (i + 1) * 100);
            return Ok((before, v));
        }
    }
    crate::log!("wallet: BuckMe stayed at {before}");
    Err(crate::lang::tr("the game took the payment, but the balance didn't go up in time").into())
}

/// Raise BuckMe to `target` by paying the difference in, the same deposit as [`credit_bank`]. Never lowers it: the
/// game takes money out of the account only through a spend or a transfer.
pub fn top_up_bank(g: &Game, target: i64) -> Result<(i64, i64), String> {
    let _ = story_purse(g)?;
    let Some(before) = balance(g, BANK_BALANCE) else {
        return Err(faulted("the balance getter"));
    };
    if target < 1 {
        return Err(crate::lang::tr("that amount can't be applied (it has to leave at least $1)").into());
    }
    let target = target.min(BUCKME_CAP);
    if target == before {
        return Ok((before, before));
    }
    if target < before {
        return Err(crate::lang::tr(
            "BuckMe only goes up from here: the game takes money out of it when you spend or transfer it",
        )
        .into());
    }
    credit_bank(g, target - before)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(max: i64, slot: u32) -> [u8; 16] {
        let mut e = [0u8; 16];
        e[..8].copy_from_slice(&max.to_le_bytes());
        e[8..12].copy_from_slice(&slot.to_le_bytes());
        e
    }
    #[test]
    fn finds_slot() {
        let t = [
            entry(400_000, 0x9E5F_7B71),
            entry(20_000, SLOT),
            entry(-1, 0xCE54_8CF5),
        ]
        .concat();
        assert_eq!(find_entry(&t, SLOT), Some(1));
        assert_eq!(find_entry(&t, 1), None);
        assert_eq!(find_entry(&t[..40], SLOT), Some(1));
        assert_eq!(find_entry(&[], SLOT), None);
    }
    #[test]
    fn bank_signatures_are_checked() {
        let peek = |rva: u64| BANK_PAY_SIGS.iter().find(|s| s.rva == rva).map(|s| s.bytes);
        assert_eq!(signatures_ok(peek), Ok(()));
        assert_eq!(
            signatures_ok(|rva| peek(rva).map(|mut b| {
                if rva == COMMIT_RVA {
                    b[0] ^= 1;
                }
                b
            })),
            Err(COMMIT_RVA)
        );
        assert_eq!(signatures_ok(|_| None), Err(NEW_TRANSACTION_RVA));
    }

    #[test]
    fn money_groups_thousands() {
        assert_eq!(money(999_999_999), "$999,999,999");
        assert_eq!(money(1_000), "$1,000");
        assert_eq!(money(999), "$999");
        assert_eq!(money(0), "$0");
    }

    #[test]
    fn walks_items() {
        use crate::garage::Item;
        let it = |ptr, hash, parent, slot| Item {
            ptr,
            hash,
            parent,
            slot,
        };
        let all = [
            it(1, 0x48C5_8E62, 0, 0),
            it(2, 0x4F31_C2D3, 1, CHARACTER_SLOTS[1]),
            it(3, 0x7B78_A969, 2, 0),
            it(4, 0xED7F_9A66, 3, 0),
            it(5, CASH, 4, SLOT),
            it(6, BANKS, 1, 0),
            it(7, ACCOUNT, 6, 0),
            it(8, CASH, 7, BANK_SLOT),
            it(9, CASH, 6, BANK_SLOT),
        ];
        assert_eq!(character_of(&all, 4), Some(1));
        assert_eq!(character_of(&all, 7), None);
        assert_eq!(
            bank_stacks(&all).iter().map(|x| x.0).collect::<Vec<_>>(),
            [8]
        );
    }
}
