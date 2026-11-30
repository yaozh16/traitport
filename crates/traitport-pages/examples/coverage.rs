//! Observe the private mapping of one allocation on the running Linux kernel.
#[cfg(target_os = "linux")]
fn main() {
    use traitport_pages::HugePageAllocator;
    use std::alloc::{GlobalAlloc, Layout};

    let mut args = std::env::args().skip(1);
    let policy = args.next().expect("allocation policy: exact or rounded");
    let requested: usize = args
        .next()
        .expect("allocation size in bytes")
        .parse()
        .unwrap();
    let granule: usize =
        std::fs::read_to_string("/sys/kernel/mm/transparent_hugepage/hpage_pmd_size")
            .unwrap()
            .trim()
            .parse()
            .unwrap();
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
    assert!(page.is_power_of_two() && requested >= granule);
    let base = HugePageAllocator::new(granule);
    let allocator = match policy.as_str() {
        "exact" => base,
        "rounded" => base.round_up_mappings(),
        _ => panic!("use exact or rounded"),
    };
    let layout = Layout::from_size_align(requested, std::mem::align_of::<usize>()).unwrap();
    let ptr = unsafe { allocator.alloc_zeroed(layout) };
    assert!(!ptr.is_null());
    for offset in (0..requested).step_by(page) {
        unsafe { ptr.add(offset).write_volatile(1) };
    }
    unsafe { ptr.add(requested - 1).write_volatile(2) };
    let smaps = std::fs::read_to_string("/proc/self/smaps").unwrap();
    let prefix = format!("{:x}-", ptr.addr());
    let mut lines = smaps.lines().skip_while(|line| !line.starts_with(&prefix));
    let header = lines
        .next()
        .expect("allocation has no separate mapping in smaps");
    let (_, end) = header
        .split_whitespace()
        .next()
        .unwrap()
        .split_once('-')
        .unwrap();
    let end = usize::from_str_radix(end, 16).unwrap();
    let unit = if policy == "rounded" {
        granule.max(page)
    } else {
        page
    };
    assert_eq!(
        end - ptr.addr(),
        requested.next_multiple_of(unit),
        "mapping includes adjacent memory"
    );
    let fields: Vec<_> = lines
        .take_while(|line| !line.split_whitespace().next().unwrap().contains('-'))
        .collect();
    let kib = |key: &str| -> usize {
        fields
            .iter()
            .find_map(|s| s.strip_prefix(key))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    let (size, rss, huge) = (kib("Size:"), kib("Rss:"), kib("AnonHugePages:"));
    let last = (end - page) as *mut libc::c_void;
    let mut resident = 0;
    // This single-threaded observer makes no intervening allocations during release.
    unsafe {
        assert_eq!(libc::mincore(last, page, &mut resident), 0);
        allocator.dealloc(ptr, layout);
        for address in [ptr.cast(), last] {
            assert_eq!(libc::mincore(address, page, &mut resident), -1);
            assert_eq!(
                std::io::Error::last_os_error().raw_os_error(),
                Some(libc::ENOMEM)
            );
        }
    }
    println!("{policy},{requested},{size},{rss},{huge}");
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This probe reads Linux transparent huge page settings and /proc/self/smaps.");
    std::process::exit(1);
}
