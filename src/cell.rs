/// Stan pojedynczej komórki automatu.
// typ może być Cell wtw gdy da się go sklonować, porównać i ma domyślną wartość
pub trait Cell: Clone + PartialEq + Default {
    /// Znak reprezentujący stan komórki
    fn to_char(&self) -> char;
    /// Komórka z podanego znaku, None jeśli znak nieznany
    fn from_char(c: char) -> Option<Self>;
}
