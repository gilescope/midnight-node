use pallas_primitives::alonzo;

use crate::MultiEraMeta;

impl MultiEraMeta<'_> {
    pub fn as_alonzo(&self) -> Option<&alonzo::Metadata> { unreachable!() 




}

    pub fn is_empty(&self) -> bool { unreachable!() 




}

    pub fn find(&self, label: alonzo::MetadatumLabel) -> Option<&alonzo::Metadatum> { unreachable!() 



}

    pub fn collect<'a, T>(&'a self) -> T
    where
        T: FromIterator<(alonzo::MetadatumLabel, &'a alonzo::Metadatum)>,
    { unreachable!() 





}
}
