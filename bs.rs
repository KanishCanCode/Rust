fn custom_binary_search<T:Ord>( arr:&[T],target:&T)->Option<usize>{
let mut low =0;
let mut high = arr.len();
while low <high{
    let mid = low+(high-low)/2;
    match arr[mid].cmp(target){
        std::cmp::Ordering::Less=>low=mid+1,
        std::cmp::Ordering::Greater=>high=mid,
        std::cmp::Ordering::Equal =>return Some(mid),
    }
}
None}
fn main(){
    let numbers = [10,20,30,40,50,60,70,80,90,90,100];
    let target =90;
    match custom_binary_search(&numbers,&target){
        Some(index)=>println!("Traget {} found at {}",target,index),
        None=>println!("Target {} not found ",target),
    }
}
