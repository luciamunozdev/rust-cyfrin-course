/* pub fn sum(nums: Vec<i32>) -> i32 {
    let n: usize = nums.len();
    let mut sum: i32 = 0;
    for i in 0..n
    {
        sum += nums[i]
    }
    sum
} */

pub fn sum(nums: Vec<i32>) -> i32 {
    let mut sum = 0;
    for n in nums {
        sum += n;
    }
    sum
}

pub fn fill(i: u32, n: usize) -> Vec<u32> {
    let mut v = vec![];

    for _ in 0..n {
        v.push(i);
    }

    v
}
