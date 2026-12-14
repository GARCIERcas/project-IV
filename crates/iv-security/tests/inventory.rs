use iv_security::checkpoint::{Mismatch, Snapshot};
use iv_security::inventory::{reconcile, Error, Measurement};
use iv_security::manifest::{parse, validate};

const PAYLOAD: &[u8] = include_bytes!("fixtures/review.ivm");
const LAB: [Measurement<'static>; 2] = [
    Measurement {
        location: "bin/probe.exe",
        publisher_id: "lab",
        sha256: [0xbb; 32],
    },
    Measurement {
        location: "bin/helper.dll",
        publisher_id: "lab",
        sha256: [0xaa; 32],
    },
];

fn check(records: &[Measurement<'_>], now: u64) -> Result<(), Error> {
    let review = validate(parse(PAYLOAD).unwrap(), 120, 7, &[("probe", "helper")]).unwrap();
    let pin = Snapshot {
        from: 100,
        until: 200,
        active_key: "offline-one",
        revoked_keys: &[],
        release: "lab-one",
        generation: 7,
        payload: PAYLOAD,
    };
    reconcile(&review, Some(&pin), now, records)
}

#[test]
fn exact_inventory_required_regardless_of_order() {
    assert_eq!(check(&LAB, 120), Ok(()));
    assert_eq!(check(&LAB, 200), Err(Error::Snapshot(Mismatch::Stale)));
    assert_eq!(check(&LAB[..1], 120), Err(Error::Count));
    assert_eq!(check(&[LAB[0]; 2], 120), Err(Error::Duplicate));
    let mut records = LAB;
    records[0].location = "bin/unlisted.exe";
    assert_eq!(check(&records, 120), Err(Error::Location));
}

#[test]
fn same_publisher_cannot_substitute_bytes_and_same_bytes_cannot_substitute_publisher() {
    for index in 0..2 {
        let mut records = LAB;
        records[index].publisher_id = "other";
        assert_eq!(check(&records, 120), Err(Error::Publisher));
        for offset in 0..32 {
            records = LAB;
            records[index].sha256[offset] ^= 1;
            assert_eq!(check(&records, 120), Err(Error::Digest));
        }
    }
}
