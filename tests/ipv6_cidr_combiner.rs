#![cfg(feature = "combiner")]

use core::str::FromStr;

use cidr::Ipv6Cidr;
use cidr_utils::combiner::Ipv6CidrCombiner;

#[test]
fn simple_test() {
    let mut combiner = Ipv6CidrCombiner::new();

    combiner.push(Ipv6Cidr::from_str("::ffff:192.168.1.100").unwrap());
    combiner.push(Ipv6Cidr::from_str("::ffff:192.168.1.101").unwrap());
    combiner.push(Ipv6Cidr::from_str("::ffff:192.168.1.102").unwrap());
    combiner.push(Ipv6Cidr::from_str("::ffff:192.168.1.103").unwrap());

    assert_eq!(1, combiner.len());
    assert_eq!("::ffff:192.168.1.100/126", combiner[0].to_string());
}

#[test]
fn should_combine_same_ip() {
    let mut combiner = Ipv6CidrCombiner::new();

    combiner.push(Ipv6Cidr::from_str("::ffff:192.168.1.100").unwrap());
    combiner.push(Ipv6Cidr::from_str("::ffff:192.168.1.100").unwrap());
    combiner.push(Ipv6Cidr::from_str("::ffff:192.168.1.100").unwrap());

    assert_eq!(1, combiner.len());
    assert_eq!("::ffff:192.168.1.100", combiner[0].to_string());
}

#[test]
fn contains_in_many() {
    let mut combiner = Ipv6CidrCombiner::new();

    for i in 0..20 {
        let networks: Vec<_> = combiner.iter().copied().collect();

        for address in (0..400).chain([u128::MAX]) {
            let address = address.into();

            assert_eq!(
                networks.iter().any(|cidr| cidr.contains(&address)),
                combiner.contains(&address)
            );
        }

        combiner.push(Ipv6Cidr::new((i * 7 % 20 * 16 + 16).into(), 126).unwrap());
    }

    assert!(combiner.contains(&16.into()));
}
