use crate::*;
use schemars::gen::SchemaGenerator;
use schemars::schema::Schema;
use serde::ser::SerializeSeq;
use std::collections::BTreeMap;
use std::vec::Vec;

#[derive(
    Clone,
    Debug,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    JsonSchema,
)]
struct VoterVotes {
    voter: Voter,
    votes: BTreeSet<Vote>,
}

#[derive(
    Clone,
    Debug,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    JsonSchema,
)]
struct Vote {
    action_id: GovernanceActionId,
    voting_procedure: VotingProcedure,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
#[wasm_bindgen]
pub struct VotingProcedures(
    pub(crate) BTreeMap<Voter, BTreeMap<GovernanceActionId, VotingProcedure>>,
);

impl_to_from!(VotingProcedures);

impl NoneOrEmpty for VotingProcedures {
    fn is_none_or_empty(&self) -> bool {
        self.0.is_empty() || self.0.values().all(|v| v.is_empty())
    }
}

#[wasm_bindgen]
impl VotingProcedures {
    pub fn new() -> Self {
        Self(BTreeMap::new())
    }

    pub fn insert(
        &mut self,
        voter: &Voter,
        governance_action_id: &GovernanceActionId,
        voting_procedure: &VotingProcedure,
    ) {
        self.0
            .entry(voter.clone())
            .or_insert_with(BTreeMap::new)
            .insert(governance_action_id.clone(), voting_procedure.clone());
    }

    pub fn get(
        &self,
        voter: &Voter,
        governance_action_id: &GovernanceActionId,
    ) -> Option<VotingProcedure> {
        self.0
            .get(voter)
            .and_then(|v| v.get(governance_action_id))
            .cloned()
    }

    pub fn get_voters(&self) -> Voters {
        Voters(self.0.keys().cloned().collect())
    }

    pub fn get_governance_action_ids_by_voter(&self, voter: &Voter) -> GovernanceActionIds {
        GovernanceActionIds(
            self.0
                .get(voter)
                .map(|v| v.keys().cloned().collect())
                .unwrap_or_default(),
        )
    }
}

impl JsonSchema for VotingProcedures {
    fn is_referenceable() -> bool { unreachable!() 

}

    fn schema_name() -> String { unreachable!() 

}

    fn json_schema(gen: &mut SchemaGenerator) -> Schema { unreachable!() 

}
}

impl serde::ser::Serialize for VotingProcedures {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    { unreachable!() 















}
}

impl<'de> serde::de::Deserialize<'de> for VotingProcedures {
    fn deserialize<D>(deserializer: D) -> Result<VotingProcedures, D::Error>
    where
        D: serde::de::Deserializer<'de>,
    { unreachable!() 










}
}
