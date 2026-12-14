use iv_graphics::*;
const CAPS: Caps = Caps {
    sm6: true,
    wave_ops: Some(true),
    wave_lane_range: Some((32, 32)),
};
const ALLOC: Admission = Admission {
    input: 65536,
    output: 65536,
    headroom: 262144,
};

#[test]
fn plans_odd_tail_and_barriers_in_order() {
    let mut queue = Timeline::new(CAPS, 2).unwrap();
    let plan = queue.reserve(129, true, ALLOC).unwrap();
    assert_eq!(
        plan.commands,
        [
            Op::Upload { bytes: 516 },
            Op::Transition(
                Buffer::Input,
                State::CopyDest,
                State::NonPixelShaderResource
            ),
            Op::Dispatch {
                variant: Variant::Wave,
                samples: 129,
                groups_x: 2
            },
            Op::Transition(Buffer::Output, State::UnorderedAccess, State::CopySource),
            Op::Readback { bytes: 8 },
        ]
    );
    let mut input = vec![42; 129];
    input[127] = u32::MAX;
    input[128] = 3;
    assert_eq!(reference(&input).unwrap(), [u32::MAX, 3]);
}

#[test]
fn unknown_wave_support_selects_baseline_and_missing_sm6_fails() {
    for caps in [
        Caps {
            wave_ops: None,
            ..CAPS
        },
        Caps {
            wave_lane_range: Some((33, 16)),
            ..CAPS
        },
        Caps {
            wave_lane_range: None,
            ..CAPS
        },
    ] {
        let mut q = Timeline::new(caps, 1).unwrap();
        assert!(matches!(
            q.reserve(1, true, ALLOC).unwrap().commands[2],
            Op::Dispatch {
                variant: Variant::Shared,
                ..
            }
        ));
    }
    assert!(matches!(
        Timeline::new(Caps { sm6: false, ..CAPS }, 1),
        Err(Error::ShaderModel)
    ));
}

#[test]
fn slot_reuse_requires_completion_and_device_loss_is_terminal() {
    let mut q = Timeline::new(CAPS, 2).unwrap();
    let a = q.reserve(128, false, ALLOC).unwrap();
    let b = q.reserve(128, false, ALLOC).unwrap();
    assert_ne!(a.slot, b.slot);
    assert_eq!(q.reserve(1, true, ALLOC), Err(Error::Busy));
    assert_eq!(q.retire(3), Err(Error::Timeline));
    assert_eq!(q.retire(a.signal), Ok(1));
    assert_eq!(q.retire(0), Err(Error::Timeline));
    assert_eq!(q.reserve(1, true, ALLOC).unwrap().slot, a.slot);
    assert_eq!(q.retire(u64::MAX), Err(Error::DeviceLost));
    assert_eq!(q.retire(b.signal), Err(Error::DeviceLost));
    assert_eq!(q.reserve(1, true, ALLOC), Err(Error::DeviceLost));
    assert_eq!(q.reserved_bytes(), 262144);
}

#[test]
fn bad_allocations_do_not_advance_the_timeline() {
    let mut q = Timeline::new(CAPS, 3).unwrap();
    for count in [0, MAX_SAMPLES + 1] {
        assert_eq!(q.reserve(count, false, ALLOC), Err(Error::DispatchSize));
    }
    assert_eq!(
        q.reserve(129, false, Admission { output: 4, ..ALLOC }),
        Err(Error::Allocation)
    );
    assert_eq!(
        q.reserve(
            1,
            false,
            Admission {
                input: u64::MAX,
                ..ALLOC
            }
        ),
        Err(Error::Budget)
    );
    assert_eq!(q.reserve(1, false, ALLOC).unwrap().signal, 1);
    q.reserve(1, false, ALLOC).unwrap();
    assert_eq!(q.reserve(1, false, ALLOC), Err(Error::Budget));
    assert_eq!(q.retire(2), Ok(2));
    assert_eq!(q.reserved_bytes(), 0);
    let largest = Admission {
        headroom: u64::MAX,
        input: 64 << 20,
        output: 1 << 20,
    };
    assert!(matches!(
        q.reserve(MAX_SAMPLES, false, largest).unwrap().commands[2],
        Op::Dispatch {
            groups_x: 65535,
            ..
        }
    ));
}
