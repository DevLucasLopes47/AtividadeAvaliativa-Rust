pub fn somar_lista(lista: &[i32]) -> i32 {
    let mut total = 0;
    for &x in lista {
        total += x;
    }
    total
}

#[test]
fn teste_soma() {
    assert_eq!(somar_lista(&[1,2,3]), 6);
}