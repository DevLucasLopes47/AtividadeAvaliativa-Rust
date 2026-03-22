pub fn ordenacao_bolha(lista: &mut [i32]) {
    let n = lista.len();
    for i in 0..n {
        for j in 0..(n-i-1) {
            if lista[j] > lista[j+1] {
                lista.swap(j, j+1);
            }
        }
    }
}

#[test]
fn teste_sort() {
    let mut v = [3,1,2];
    ordenacao_bolha(&mut v);
    assert_eq!(v, [1,2,3]);
}