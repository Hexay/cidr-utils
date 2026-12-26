#![cfg(feature = "iterator")]

use core::str::FromStr;

use cidr::Ipv4Cidr;
use cidr_utils::iterator::Ipv4CidrU8ArrayIterator;

#[test]
fn nth_past_the_end() {
    let cidr = Ipv4Cidr::from_str("192.168.1.0/24").unwrap();

    for n in [254, 1000, usize::MAX] {
        let mut iterator = Ipv4CidrU8ArrayIterator::new(&cidr);

        assert_eq!(Some([192, 168, 1, 0]), iterator.next());
        assert_eq!(Some([192, 168, 1, 255]), iterator.next_back());
        assert_eq!(None, iterator.nth(n));
        assert_eq!((0, Some(0)), iterator.size_hint());
        assert_eq!(None, iterator.next());

        let mut iterator = Ipv4CidrU8ArrayIterator::new(&cidr);

        assert_eq!(Some([192, 168, 1, 255]), iterator.next_back());
        assert_eq!(None, iterator.nth_back(n + (n == 254) as usize));
        assert_eq!((0, Some(0)), iterator.size_hint());
        assert_eq!(None, iterator.next_back());
    }
}
