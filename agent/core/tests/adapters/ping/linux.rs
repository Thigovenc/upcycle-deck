use super::*;

#[test]
fn reads_the_time() {
    let answer =
        "PING 1.1.1.1 (1.1.1.1) 56(84) bytes of data.\n64 bytes from 1.1.1.1: icmp_seq=1 ttl=57 time=12.3 ms\n";
    assert_eq!(time(answer), Some(12));
    assert_eq!(
        time("1 packets transmitted, 0 received, 100% packet loss, time 0ms"),
        None
    );
}
