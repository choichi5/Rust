#[test] // 2) 다음 줄에 나오는 함수가 '테스트 함수' 이게 하는 어노테이션

fn test(){
    println!("1+...+100={}",get_sum(100)); // 3) 테스트 모드에서도 출력할 수 있다.
    assert_eq!(5050, get_sum(100)); // 4)get_sum(100) 결괏값이 5050이면 ok, 아니면 fail
}

#[cfg(test)] // 5) 테스트 모드로 컴파일 될 때만 컴파일되게하는 어노테이션
fn get_sum(n:u32) -> u32 {
    let mut sum:u32 = 0;

    for i in 1..=n {
        sum += i;
    }

    return sum;
}