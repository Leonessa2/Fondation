//! Une écriture binaire très courte pour les chiffres du jeu (D1900).
//!
//! Avant, le navigateur téléchargeait les fichiers `donnees/*.toml` et tout le code pour les lire : la moitié du poids du
//! moteur, relue à chaque ouverture. Maintenant, c'est la construction qui les lit (`crates/moteur-wasm/build.rs`) ; le
//! navigateur reçoit les mêmes valeurs, déjà rangées dans l'ordre des champs.
//!
//! Rien n'y décrit les valeurs : on ne relit qu'avec les mêmes types que ceux qui ont écrit. C'est garanti par
//! construction (le même dépôt fabrique les deux), et vérifié par les tests. Ce format ne sort jamais du programme : ni
//! base de données, ni réseau.

use std::fmt;

use serde::de::{self, DeserializeSeed, IntoDeserializer, Visitor};
use serde::Deserialize;

/// Une valeur que ce format ne sait pas écrire, ou des octets qui ne correspondent pas au type demandé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Illisible;

impl fmt::Display for Illisible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("données compactes illisibles")
    }
}
impl std::error::Error for Illisible {}
impl de::Error for Illisible {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Illisible
    }
}
impl serde::ser::Error for Illisible {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Illisible
    }
}

// ---------------------------------------------------------------------------------------
// Lecture
// ---------------------------------------------------------------------------------------

/// Relit une valeur écrite par [`ecrire`].
pub fn lire<'de, T: Deserialize<'de>>(octets: &'de [u8]) -> Result<T, Illisible> {
    let mut lecteur = Lecteur { reste: octets };
    let valeur = T::deserialize(&mut lecteur)?;
    if lecteur.reste.is_empty() {
        Ok(valeur)
    } else {
        Err(Illisible)
    }
}

struct Lecteur<'de> {
    reste: &'de [u8],
}

impl<'de> Lecteur<'de> {
    #[inline(never)]
    fn prendre(&mut self, n: usize) -> Result<&'de [u8], Illisible> {
        let (pris, reste) = self.reste.split_at_checked(n).ok_or(Illisible)?;
        self.reste = reste;
        Ok(pris)
    }

    fn octet(&mut self) -> Result<u8, Illisible> {
        Ok(self.prendre(1)?[0])
    }

    /// Un entier par groupes de 7 bits, les plus petits d'abord.
    #[inline(never)]
    fn entier(&mut self) -> Result<u64, Illisible> {
        let mut n = 0u64;
        for rang in 0..10 {
            let o = self.octet()?;
            n |= u64::from(o & 127) << (7 * rang);
            if o < 128 {
                return Ok(n);
            }
        }
        Err(Illisible)
    }

    fn signe(&mut self) -> Result<i64, Illisible> {
        let n = self.entier()?;
        Ok((n >> 1) as i64 ^ -((n & 1) as i64))
    }

    #[inline(never)]
    fn reel(&mut self) -> Result<f64, Illisible> {
        let mut o = [0; 8];
        o.copy_from_slice(self.prendre(8)?);
        Ok(f64::from_le_bytes(o))
    }

    #[inline(never)]
    fn texte(&mut self) -> Result<&'de str, Illisible> {
        let n = self.taille()?;
        std::str::from_utf8(self.prendre(n)?).map_err(|_| Illisible)
    }

    fn taille(&mut self) -> Result<usize, Illisible> {
        let n = usize::try_from(self.entier()?).map_err(|_| Illisible)?;
        // Chaque élément tient au moins un octet, ou presque : un nombre plus grand est une erreur de lecture.
        if n > self.reste.len() + 64 {
            return Err(Illisible);
        }
        Ok(n)
    }
}

/// Les valeurs qui se suivent : une liste, une table, un couple.
struct Suite<'a, 'de> {
    lecteur: &'a mut Lecteur<'de>,
    reste: usize,
}

impl<'de> de::SeqAccess<'de> for Suite<'_, 'de> {
    type Error = Illisible;
    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        graine: T,
    ) -> Result<Option<T::Value>, Illisible> {
        if self.reste == 0 {
            return Ok(None);
        }
        self.reste -= 1;
        graine.deserialize(&mut *self.lecteur).map(Some)
    }
    fn size_hint(&self) -> Option<usize> {
        Some(self.reste)
    }
}

impl<'de> de::MapAccess<'de> for Suite<'_, 'de> {
    type Error = Illisible;
    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        graine: K,
    ) -> Result<Option<K::Value>, Illisible> {
        de::SeqAccess::next_element_seed(self, graine)
    }
    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        graine: V,
    ) -> Result<V::Value, Illisible> {
        graine.deserialize(&mut *self.lecteur)
    }
    fn size_hint(&self) -> Option<usize> {
        Some(self.reste)
    }
}

/// Les champs d'une structure, dans leur ordre ; ceux que l'écriture a passés (`skip_serializing_if`) prennent leur
/// valeur par défaut.
struct Champs<'a, 'de> {
    lecteur: &'a mut Lecteur<'de>,
    passes: &'de [u8],
    rang: u8,
}

impl<'de> de::SeqAccess<'de> for Champs<'_, 'de> {
    type Error = Illisible;
    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        graine: T,
    ) -> Result<Option<T::Value>, Illisible> {
        let rang = self.rang;
        self.rang += 1;
        if self.passes.contains(&rang) {
            return Ok(None);
        }
        graine.deserialize(&mut *self.lecteur).map(Some)
    }
}

struct Variante<'a, 'de>(&'a mut Lecteur<'de>);

impl<'de> de::EnumAccess<'de> for Variante<'_, 'de> {
    type Error = Illisible;
    type Variant = Self;
    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
        graine: V,
    ) -> Result<(V::Value, Self), Illisible> {
        let rang = u32::try_from(self.0.entier()?).map_err(|_| Illisible)?;
        let quoi = graine.deserialize(IntoDeserializer::<Illisible>::into_deserializer(rang))?;
        Ok((quoi, self))
    }
}

impl<'de> de::VariantAccess<'de> for Variante<'_, 'de> {
    type Error = Illisible;
    fn unit_variant(self) -> Result<(), Illisible> {
        Ok(())
    }
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(
        self,
        graine: T,
    ) -> Result<T::Value, Illisible> {
        graine.deserialize(self.0)
    }
    fn tuple_variant<V: Visitor<'de>>(self, n: usize, visiteur: V) -> Result<V::Value, Illisible> {
        de::Deserializer::deserialize_tuple(self.0, n, visiteur)
    }
    fn struct_variant<V: Visitor<'de>>(
        self,
        champs: &'static [&'static str],
        visiteur: V,
    ) -> Result<V::Value, Illisible> {
        de::Deserializer::deserialize_struct(self.0, "", champs, visiteur)
    }
}

macro_rules! lire_nombres {
    ($lire:ident, $visiter:ident : $($nom:ident)*) => {$(
        fn $nom<V: Visitor<'de>>(self, visiteur: V) -> Result<V::Value, Illisible> {
            visiteur.$visiter(self.$lire()?)
        }
    )*};
}

impl<'de> de::Deserializer<'de> for &mut Lecteur<'de> {
    type Error = Illisible;

    lire_nombres!(entier, visit_u64: deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64);
    lire_nombres!(signe, visit_i64: deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64);
    lire_nombres!(reel, visit_f64: deserialize_f32 deserialize_f64);
    lire_nombres!(texte, visit_borrowed_str: deserialize_str deserialize_string deserialize_identifier);

    fn deserialize_bool<V: Visitor<'de>>(self, visiteur: V) -> Result<V::Value, Illisible> {
        visiteur.visit_bool(self.octet()? == 1)
    }
    fn deserialize_option<V: Visitor<'de>>(self, visiteur: V) -> Result<V::Value, Illisible> {
        match self.octet()? {
            0 => visiteur.visit_none(),
            _ => visiteur.visit_some(self),
        }
    }
    fn deserialize_unit<V: Visitor<'de>>(self, visiteur: V) -> Result<V::Value, Illisible> {
        visiteur.visit_unit()
    }
    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visiteur: V,
    ) -> Result<V::Value, Illisible> {
        visiteur.visit_unit()
    }
    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visiteur: V,
    ) -> Result<V::Value, Illisible> {
        visiteur.visit_newtype_struct(self)
    }
    fn deserialize_seq<V: Visitor<'de>>(self, visiteur: V) -> Result<V::Value, Illisible> {
        let reste = self.taille()?;
        visiteur.visit_seq(Suite {
            lecteur: self,
            reste,
        })
    }
    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        reste: usize,
        visiteur: V,
    ) -> Result<V::Value, Illisible> {
        visiteur.visit_seq(Suite {
            lecteur: self,
            reste,
        })
    }
    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        reste: usize,
        visiteur: V,
    ) -> Result<V::Value, Illisible> {
        self.deserialize_tuple(reste, visiteur)
    }
    fn deserialize_map<V: Visitor<'de>>(self, visiteur: V) -> Result<V::Value, Illisible> {
        let reste = self.taille()?;
        visiteur.visit_map(Suite {
            lecteur: self,
            reste,
        })
    }
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visiteur: V,
    ) -> Result<V::Value, Illisible> {
        let n = usize::from(self.octet()?);
        let passes = self.prendre(n)?;
        visiteur.visit_seq(Champs {
            lecteur: self,
            passes,
            rang: 0,
        })
    }
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visiteur: V,
    ) -> Result<V::Value, Illisible> {
        visiteur.visit_enum(Variante(self))
    }

    // Rien, dans les octets, ne dit ce qu'ils sont : une énumération étiquetée ou un champ inconnu ne se lisent pas ici.
    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Illisible> {
        Err(Illisible)
    }
    fn deserialize_ignored_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Illisible> {
        Err(Illisible)
    }
    fn deserialize_char<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Illisible> {
        Err(Illisible)
    }
    fn deserialize_bytes<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Illisible> {
        Err(Illisible)
    }
    fn deserialize_byte_buf<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Illisible> {
        Err(Illisible)
    }

    fn is_human_readable(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------------------
// Écriture (à la construction seulement : le navigateur n'écrit jamais ce format)
// ---------------------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
pub use ecriture::ecrire;

#[cfg(not(target_arch = "wasm32"))]
mod ecriture {
    use serde::ser::{self, Serialize};

    use super::Illisible;

    /// Écrit une valeur ; [`super::lire`] la relit avec le même type.
    pub fn ecrire<T: Serialize>(valeur: &T) -> Result<Vec<u8>, Illisible> {
        let mut octets = Vec::new();
        valeur.serialize(Ecrivain(&mut octets))?;
        Ok(octets)
    }

    struct Ecrivain<'a>(&'a mut Vec<u8>);

    impl Ecrivain<'_> {
        fn entier(&mut self, mut n: u64) {
            while n >= 128 {
                self.0.push((n & 127) as u8 | 128);
                n >>= 7;
            }
            self.0.push(n as u8);
        }
    }

    /// Des valeurs qui se suivent, sans rien entre elles.
    struct Suite<'a>(&'a mut Vec<u8>);

    impl Suite<'_> {
        fn ajouter<T: Serialize + ?Sized>(&mut self, valeur: &T) -> Result<(), Illisible> {
            valeur.serialize(Ecrivain(self.0))
        }
    }

    /// Les champs d'une structure : d'abord ceux qui sont passés (leur nombre, puis leurs rangs), puis les autres.
    struct Champs<'a> {
        sortie: &'a mut Vec<u8>,
        ecrits: Vec<u8>,
        passes: Vec<u8>,
        rang: u8,
    }

    impl Champs<'_> {
        fn ajouter<T: Serialize + ?Sized>(&mut self, valeur: &T) -> Result<(), Illisible> {
            self.rang = self.rang.checked_add(1).ok_or(Illisible)?;
            valeur.serialize(Ecrivain(&mut self.ecrits))
        }
        fn passer(&mut self) -> Result<(), Illisible> {
            self.passes.push(self.rang);
            self.rang = self.rang.checked_add(1).ok_or(Illisible)?;
            Ok(())
        }
        fn finir(self) -> Result<(), Illisible> {
            self.sortie
                .push(u8::try_from(self.passes.len()).map_err(|_| Illisible)?);
            self.sortie.extend(self.passes);
            self.sortie.extend(self.ecrits);
            Ok(())
        }
    }

    macro_rules! ecrire_entiers {
        ($($nom:ident $type:ty),*) => {$(
            fn $nom(mut self, n: $type) -> Result<(), Illisible> {
                self.entier(n.into());
                Ok(())
            }
        )*};
    }
    macro_rules! ecrire_signes {
        ($($nom:ident $type:ty),*) => {$(
            fn $nom(mut self, n: $type) -> Result<(), Illisible> {
                let n = i64::from(n);
                self.entier((n << 1 ^ n >> 63) as u64);
                Ok(())
            }
        )*};
    }

    impl<'a> ser::Serializer for Ecrivain<'a> {
        type Ok = ();
        type Error = Illisible;
        type SerializeSeq = Suite<'a>;
        type SerializeTuple = Suite<'a>;
        type SerializeTupleStruct = Suite<'a>;
        type SerializeTupleVariant = Suite<'a>;
        type SerializeMap = Suite<'a>;
        type SerializeStruct = Champs<'a>;
        type SerializeStructVariant = Champs<'a>;

        ecrire_entiers!(serialize_u8 u8, serialize_u16 u16, serialize_u32 u32, serialize_u64 u64);
        ecrire_signes!(serialize_i8 i8, serialize_i16 i16, serialize_i32 i32, serialize_i64 i64);

        fn serialize_bool(self, oui: bool) -> Result<(), Illisible> {
            self.0.push(u8::from(oui));
            Ok(())
        }
        fn serialize_f32(self, x: f32) -> Result<(), Illisible> {
            self.serialize_f64(f64::from(x))
        }
        fn serialize_f64(self, x: f64) -> Result<(), Illisible> {
            self.0.extend(x.to_le_bytes());
            Ok(())
        }
        fn serialize_char(self, _: char) -> Result<(), Illisible> {
            Err(Illisible)
        }
        fn serialize_str(mut self, texte: &str) -> Result<(), Illisible> {
            self.entier(texte.len() as u64);
            self.0.extend(texte.as_bytes());
            Ok(())
        }
        fn serialize_bytes(self, _: &[u8]) -> Result<(), Illisible> {
            Err(Illisible)
        }
        fn serialize_none(self) -> Result<(), Illisible> {
            self.0.push(0);
            Ok(())
        }
        fn serialize_some<T: Serialize + ?Sized>(self, valeur: &T) -> Result<(), Illisible> {
            self.0.push(1);
            valeur.serialize(self)
        }
        fn serialize_unit(self) -> Result<(), Illisible> {
            Ok(())
        }
        fn serialize_unit_struct(self, _: &'static str) -> Result<(), Illisible> {
            Ok(())
        }
        fn serialize_unit_variant(
            mut self,
            _: &'static str,
            rang: u32,
            _: &'static str,
        ) -> Result<(), Illisible> {
            self.entier(rang.into());
            Ok(())
        }
        fn serialize_newtype_struct<T: Serialize + ?Sized>(
            self,
            _: &'static str,
            valeur: &T,
        ) -> Result<(), Illisible> {
            valeur.serialize(self)
        }
        fn serialize_newtype_variant<T: Serialize + ?Sized>(
            mut self,
            _: &'static str,
            rang: u32,
            _: &'static str,
            valeur: &T,
        ) -> Result<(), Illisible> {
            self.entier(rang.into());
            valeur.serialize(self)
        }
        fn serialize_seq(mut self, n: Option<usize>) -> Result<Suite<'a>, Illisible> {
            self.entier(n.ok_or(Illisible)? as u64);
            Ok(Suite(self.0))
        }
        fn serialize_tuple(self, _: usize) -> Result<Suite<'a>, Illisible> {
            Ok(Suite(self.0))
        }
        fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Suite<'a>, Illisible> {
            Ok(Suite(self.0))
        }
        fn serialize_tuple_variant(
            mut self,
            _: &'static str,
            rang: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Suite<'a>, Illisible> {
            self.entier(rang.into());
            Ok(Suite(self.0))
        }
        fn serialize_map(self, n: Option<usize>) -> Result<Suite<'a>, Illisible> {
            self.serialize_seq(n)
        }
        fn serialize_struct(self, _: &'static str, _: usize) -> Result<Champs<'a>, Illisible> {
            Ok(Champs {
                sortie: self.0,
                ecrits: Vec::new(),
                passes: Vec::new(),
                rang: 0,
            })
        }
        fn serialize_struct_variant(
            mut self,
            nom: &'static str,
            rang: u32,
            _: &'static str,
            n: usize,
        ) -> Result<Champs<'a>, Illisible> {
            self.entier(rang.into());
            self.serialize_struct(nom, n)
        }
        fn is_human_readable(&self) -> bool {
            false
        }
    }

    macro_rules! suite {
        ($($trait:ident $ajouter:ident),*) => {$(
            impl ser::$trait for Suite<'_> {
                type Ok = ();
                type Error = Illisible;
                fn $ajouter<T: Serialize + ?Sized>(&mut self, valeur: &T) -> Result<(), Illisible> {
                    self.ajouter(valeur)
                }
                fn end(self) -> Result<(), Illisible> {
                    Ok(())
                }
            }
        )*};
    }
    suite!(
        SerializeSeq serialize_element,
        SerializeTuple serialize_element,
        SerializeTupleStruct serialize_field,
        SerializeTupleVariant serialize_field
    );
    impl ser::SerializeMap for Suite<'_> {
        type Ok = ();
        type Error = Illisible;
        fn serialize_key<T: Serialize + ?Sized>(&mut self, cle: &T) -> Result<(), Illisible> {
            self.ajouter(cle)
        }
        fn serialize_value<T: Serialize + ?Sized>(&mut self, valeur: &T) -> Result<(), Illisible> {
            self.ajouter(valeur)
        }
        fn end(self) -> Result<(), Illisible> {
            Ok(())
        }
    }
    macro_rules! champs {
        ($($trait:ident),*) => {$(
            impl ser::$trait for Champs<'_> {
                type Ok = ();
                type Error = Illisible;
                fn serialize_field<T: Serialize + ?Sized>(
                    &mut self,
                    _: &'static str,
                    valeur: &T,
                ) -> Result<(), Illisible> {
                    self.ajouter(valeur)
                }
                fn skip_field(&mut self, _: &'static str) -> Result<(), Illisible> {
                    self.passer()
                }
                fn end(self) -> Result<(), Illisible> {
                    self.finir()
                }
            }
        )*};
    }
    champs!(SerializeStruct, SerializeStructVariant);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde::Serialize;

    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    enum Sorte {
        Vide,
        Une(f64),
        Deux(i8, String),
        Nommee {
            #[serde(default, skip_serializing_if = "Option::is_none")]
            a: Option<u8>,
            b: [f64; 2],
        },
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Tout {
        grand: u64,
        negatif: i64,
        reel: f64,
        texte: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        passee: Vec<u32>,
        option: Option<bool>,
        table: BTreeMap<String, Vec<Sorte>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        derniere: Option<String>,
    }

    fn exemple(passee: Vec<u32>) -> Tout {
        Tout {
            grand: u64::MAX,
            negatif: i64::MIN,
            reel: 0.1 + 0.2,
            texte: "Téidite « brute »".into(),
            passee,
            option: Some(false),
            table: BTreeMap::from([
                ("vide".into(), vec![]),
                (
                    "pleine".into(),
                    vec![
                        Sorte::Vide,
                        Sorte::Une(-0.0),
                        Sorte::Deux(-128, "x".into()),
                        Sorte::Nommee {
                            a: None,
                            b: [1.5, 2.0],
                        },
                        Sorte::Nommee {
                            a: Some(200),
                            b: [0.0, f64::MAX],
                        },
                    ],
                ),
            ]),
            derniere: None,
        }
    }

    #[test]
    fn tout_se_relit_a_l_identique() {
        for valeur in [exemple(vec![]), exemple(vec![0, 127, 128, u32::MAX])] {
            let octets = ecrire(&valeur).unwrap();
            assert_eq!(lire::<Tout>(&octets).unwrap(), valeur);
            // Un octet de moins ou de trop : refusé, jamais une valeur au hasard.
            assert!(lire::<Tout>(&octets[..octets.len() - 1]).is_err());
            assert!(lire::<Tout>(&[octets.as_slice(), &[0]].concat()).is_err());
        }
    }
}
