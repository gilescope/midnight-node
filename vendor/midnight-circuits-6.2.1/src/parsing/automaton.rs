// This file is part of MIDNIGHT-ZK.
// Copyright (C) 2025 Midnight Foundation
// SPDX-License-Identifier: Apache-2.0
// Licensed under the Apache License, Version 2.0 (the "License");
// You may not use this file except in compliance with the License.
// You may obtain a copy of the License at
// http://www.apache.org/licenses/LICENSE-2.0
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

// This module implements a basic library for the conversion of regular
// expressions (as defined in `regex.rs`) into deterministic finite automata
// (DFA). It proceeds as follows:
//
//  - `Regex` -> `RawAutomaton` (non-deterministic automaton). This does not
//    enforce minimality, or determinism (i.e., multiple transitions from the
//    same state may be labelled with the same byte, or no byte at all).
//
//  - `RawAutomaton` -> `Automaton` (deterministic automaton). Uses the standard
//    powerset construction to construct a normalised automaton whose
//    transitions are represented by a `HashMap`. Dead states are also removed
//    with `RawAutomaton::remove_dead_states`.
//
//  - `Automaton.minimise` (minimisation). Implements Hopcroft's algorithm to
//    compute the Nerode's congruence of the automaton. It intuitively detects
//    states that are indistinguishable, and merges them to yield a smaller
//    transition table.
//
// The module also implements a couple of tests with a minimal alphabet (only
// bytes 0,1,2 are allowed) to check the validity of the constructions.

use std::{collections::hash_map::Entry, fmt::Debug, hash::Hash, iter::once};

use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};

/// Maximal size of the alphabet of an automaton/regex, since input characters
/// are represented by `AssignedByte`. The parser (`automaton_chip::parse`) is
/// using this information to store automaton final states in the transition
/// table, by encoding them as impossible transitions starting from the said
/// state, and labelled with letter `ALPHABET_MAX_SIZE`. This bound is also
/// needed to represent letters as u8.
pub const ALPHABET_MAX_SIZE: usize = 256;

/// A letter from the automaton alphabet. Includes output markers.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct Letter {
    /// The actual byte represented by the letter.
    pub char: u8,
    /// The potential marker of the letter. By convention, 0 means no marker.
    pub marker: usize,
}

impl From<u8> for Letter {
    fn from(value: u8) -> Self {
        Letter {
            char: value,
            marker: 0,
        }
    }
}

impl From<&u8> for Letter {
    fn from(value: &u8) -> Self { unreachable!() 

}
}

impl Letter {
    /// Encodes a `Letter` bijectively as a usize, in order to use them more
    /// easily as vector indexes. The size of the encoding is polynomial in the
    /// number of different markers and the alphabet size.
    pub fn encode(&self, alphabet_size: usize, markers: &[usize]) -> usize { unreachable!() 


}

    /// Inverse function of `Letter::encode`.
    pub fn decode(letter_encoding: usize, alphabet_size: usize, markers: &[usize]) -> Self { unreachable!() 




}

    /// Maximal output of the function `Letter::encode`.
    pub fn encoding_bound(alphabet_size: usize, markers: &[usize]) -> usize { unreachable!() 

}
}

/// A type for non-deterministic finite automata with a parametric type to
/// represent its states.
#[derive(Clone, Debug)]
pub(super) struct RawAutomaton {
    /// Indicator of whether the automaton is deterministic.
    deterministic: bool,
    /// Indicator of whether the automaton is complete.
    complete: bool,
    /// The initial state of the automaton.
    initial_state: usize,
    /// The final states of the automaton.
    final_states: FxHashSet<usize>,
    /// The set of transitions, where `self.transitions[state]` is the vector of
    /// successors (i.e., pairs (letter, target state)) of the state `state`.
    /// The vector will always have one entry per state (even if no transitions
    /// start from this state). In particular, `self.transition.len()` is the
    /// number of states of `self`.
    ///
    /// At this stage, this transition table is simply a
    /// collection of transitions with no check of redundancy or
    /// determinism. This will be handled during the conversion into the
    /// more structured type `Automaton`.
    transitions: Vec<Vec<(Letter, usize)>>,
    /// All markers effectively used in the automaton.
    markers: FxHashSet<usize>,
}

/// Type for representing reachability graphs for automata, that is, its set of
/// transitions without letters.
type ReachGraph = Vec<FxHashSet<usize>>;

/// A normalised model of a deterministic (but not necessarily complete) finite
/// automaton operating on bytes. The set of states is implicitly represented by
/// the range `0..nb_states`.
#[derive(Clone, Debug)]
pub struct Automaton {
    /// Upper bound on the number of reachable states.
    pub nb_states: usize,
    /// The initial state of the automaton.
    pub initial_state: usize,
    /// The final states of the automaton.
    pub final_states: FxHashSet<usize>,
    /// `transitions.get(state,byte)` returns the transition target and its
    /// marker upon reading input `byte` in state `state`. A key may be
    /// undefined, in which case it means the automaton jumps into an
    /// implicit deadlock state.
    ///
    /// Note: For this hashmap, we use a fast but non cryptographically secure
    /// hasher (`FxBuildHasher`). This has no effect on soundness, apart from
    /// the `serialization` module relying on this hasher's determinism for
    /// testing purposes. Still, one could theoretically construct an automaton
    /// inducing a lot of collisions, making its circuit configuration
    /// abnormally slow. This however has no effect on the verifier time, and
    /// does not affect users that only access the parsers we provide
    /// through the standard library.
    pub transitions: FxHashMap<(usize, u8), (usize, usize)>,
}

// Basic automaton constructions.
impl RawAutomaton {
    /// Creates an empty automaton with a unique default state.
    pub(super) fn empty() -> Self { unreachable!() 








}

    /// Creates an automaton recognising only the empty word.
    pub(super) fn epsilon() -> Self { unreachable!() 








}

    /// An automaton that accepts a finite concatenation of disjunctions of
    /// bytes. The alphabet size can be specified, which effectively filters
    /// out any transition involving a byte outside of the alphabet.
    pub(super) fn byte_concat(word: &[Vec<Letter>], alphabet_size: usize) -> Self { unreachable!() 























}

    /// Creates an automaton accepting any unmarked word.
    pub(super) fn universal(alphabet_size: usize) -> Self { unreachable!() 














}

    /// Creates an automaton recognising the same language as `self` + the empty
    /// word epsilon. As this operation is quite common, saving even one state
    /// in this construction can have an observable effect on the load of the
    /// final minimisation of a big regex.
    ///
    /// Since the modification to the automaton are often small, this function
    /// operates by mutating the argument to avoid cloning the entire structure.
    pub(super) fn make_optional(self) -> Self { unreachable!() 
































}
}

// Functions for graph analysis in automata.

/// Computes the reverse graph of a simplified automaton graph.
fn reverse_graph(graph: &ReachGraph) -> ReachGraph { unreachable!() 







}

impl RawAutomaton {
    /// Computes the simplified reachability graph of an automaton, i.e., the
    /// transitions without letters. Computing once and for all a simplified
    /// graph tends to make the code more efficient when the transition table
    /// has to be traversed many times, since there are often 10~100 transitions
    /// between the same two states.
    fn simplified_graph(&self) -> ReachGraph { unreachable!() 







}

    /// Computes the set of states of an automaton that are both reachable from
    /// the initial state, and can reach a final state.
    fn live_states(&self) -> FxHashSet<usize> { unreachable!() 


























}

    /// Checks if the graph contains a self loop on `self.initial_state`. Under
    /// the assumption that all states of the automaton are reachable (invariant
    /// of `Regex::to_automaton_serialized`), it suffices to check whether there
    /// exists a transition pointing to the initial state.
    fn loop_on_initial(&self) -> bool { unreachable!() 



}

    /// Checks whether final states have no successors.
    fn nothing_after_final(&self) -> bool { unreachable!() 

}
}

// Post processing of automata handling the aftermath of a suboptimal operation.
impl RawAutomaton {
    /// Updates the set of transitions of an automaton accordingly to an update
    /// function. If the update function returns `None` on a given state, all
    /// transitions involving it are removed. The set of markers is then
    /// recomputed to reflect any removals.
    ///
    /// The function additionally takes the minimal value of the updated
    /// states (`offset`) to simplify construction of the transition table.
    fn filter_map_transitions(
        transitions: &[Vec<(Letter, usize)>],
        f: impl Fn(usize) -> Option<usize>,
        new_nb_states: usize,
        offset: usize,
    ) -> (Vec<Vec<(Letter, usize)>>, FxHashSet<usize>) { unreachable!() 













}

    /// Removes non reachable states, or states that are not backward-reachable
    /// from the final states. Preserves determinism but *not* completeness,
    /// since dead states are removed; therefore the field `complete` is set to
    /// `false`.
    ///
    /// Also updates the `markers` field to account for some markers potentially
    /// disappearing from the transition table.
    fn remove_dead_states(self) -> Self { unreachable!() 







































}

    /// Checks if an automaton is deterministic. If the field `deterministic` is
    /// set to true, nothing is done; otherwise, this function scans the
    /// transition table to rule out a potential false negative.
    ///
    /// If a successful check is performed, the `determinisitc` field is
    /// updated.
    pub(super) fn check_determinism(self) -> Self { unreachable!() 








}
}

// Implementation of determinisation.
impl RawAutomaton {
    /// Performs the powerset construction for `self`, assuming
    /// `self.transition` as a transition table, and all states of `initials` as
    /// initial state. Then assigns the final result to `self`.
    ///
    /// Note: if `completion` is set to false, the automaton is guaranteed not
    /// to have dead states if `self` did not have any either.
    fn powerset_construction(
        self,
        initials: &[usize],
        completion: bool,
        alphabet_size: usize,
    ) -> Self { unreachable!() 



















































































}

    /// Computes a deterministic version of an automaton, using the powerset
    /// construction.
    pub(super) fn determinise(self, completion: bool, alphabet_size: usize) -> Self { unreachable!() 






}
}

// Implementation of automaton combination operations.
impl RawAutomaton {
    /// Computes the union of a collection of automata.
    ///
    /// The automaton is obtained by alpha-renaming all states of the different
    /// automata to avoid collisions (a state `s` of automata number `i` will be
    /// represented by `s + offsets[i]`). Then the final automaton is simply
    /// obtained by performing a powerstate construction whose initial state
    /// is the set of all initial states of the original automaton.
    pub(super) fn union(automata: &[Self], alphabet_size: usize) -> Self { unreachable!() 























}

    /// Computes an automaton for the concatenation of an arbitrary number of
    /// languages.
    ///
    /// Renames states of the automata to ensure they are disjoint and, in
    /// general, simply plugs the final states of each automata to the
    /// initial state of the subsequent one. Removes some dead states when
    /// these final states have no successors.
    pub(super) fn concat(automata: &[Self]) -> Self { unreachable!() 
































































































}

    /// Computes an automaton for the intersection of two languages. The
    /// intersection takes markers into account: two copies of letter `a`
    /// with different (non-0) markers are considered as different letters.
    /// However, `a` marked with 0 will be unified with `a` with a non-0
    /// marker.
    ///
    /// Apart from that, the intersection is a classical carthesian-product
    /// construction, i.e., it is simply an automaton whose states are pairs of
    /// states of the initial automata. A pair `(s1,s2)` is encoded as `s1 * n +
    /// s2`, where `n` is the number of states of `rhs`.
    pub(super) fn inter(&self, rhs: &Self) -> Self { unreachable!() 

































































































}
}

impl RawAutomaton {
    /// Computes an automaton for the complement of a language.
    /// Assumes that all states are numbered from 0 to `self.nb_states - 1`, and
    /// that the automaton is deterministic and complete. Mutates the
    /// argument.
    pub(super) fn complement(self) -> Self { unreachable!() 












}

    /// Computes an automaton for the iteration (Kleene star) of a language.
    /// Only considers a non-null number of iterations. Mutates the
    /// argument, by copying all outgoing transitions from the initial
    /// state, to each of the final states.
    pub(super) fn strict_repeat(self) -> Self { unreachable!() 
















}

    /// Removes final states and redirects any transition pointing to them to
    /// the a given state of `self` instead. Assumes there are no outgoing
    /// transitions from final states. Also makes the initial state final.
    fn redirect_final_to_initial(self) -> Self { unreachable!() 

































}

    /// Computes an automaton for the iteration (Kleene star) of a language,
    /// including 0 iterations. Mutates the argument. A smaller automaton can be
    /// computed using `self.redirect_final_to_initial()` when there are no
    /// loops on the initial state nor outgoing transitions from the final
    /// states.
    pub(super) fn weak_repeat(self) -> Self { unreachable!() 












}
}

// Implementation of automaton minimisation.
impl RawAutomaton {
    /// Computes the Nerode equivalence classes for the set of states of an
    /// automaton, i.e., two states are equivalent if they accept exactly the
    /// same inputs. The implementation represents sets of states by boolean
    /// vectors. The function also returns the size of the effective
    /// alphabet.
    fn nerode_congruence(&self, alphabet_size: usize, markers: &[usize]) -> Vec<Vec<bool>> { unreachable!() 


















































































}

    /// Implementation of minimisation using the Nerode's congruence. It simply
    /// numbers each equivalence class, and generates the transitions between
    /// the different classes accordingly. Correctness assumes the automaton is
    /// deterministic.
    ///
    /// Will only be called once, just before converting the `RawAutomaton` to
    /// `Automaton`. Additionally calls are performed when serializing, since it
    /// may compress the resulting `RawAutomaton` which will be serialized
    /// anyway.
    pub(super) fn minimise(self, alphabet_size: usize) -> Self { unreachable!() 

































}
}

impl RawAutomaton {
    /// Exhibits a path from the initial state to a given state in the
    /// automaton. Panics if such a path does not exist, or if the automaton
    /// is not deterministic (ignoring output-determinism).
    fn witness_reachability(&self, state: usize) -> Vec<u8> { unreachable!() 



























}

    /// Conversion into a minimal deterministic automaton. Mutates the argument
    /// to determinise it.
    pub(super) fn normalise(self) -> Automaton { unreachable!() 









































}
}

impl Automaton {
    /// Renames the states by off-setting states by a constant number. Can be
    /// useful when handling several independent automaton at the same time (to
    /// ensure their state numbers do not overlap).
    pub fn offset_states(&self, offset: usize) -> Self {
        Self {
            nb_states: self.nb_states + offset,
            initial_state: self.initial_state + offset,
            final_states: self.final_states.iter().map(|s| s + offset).collect::<FxHashSet<_>>(),
            transitions: self
                .transitions
                .iter()
                .map(|((source, letter), (target, marker))| {
                    ((*source + offset, *letter), (*target + offset, *marker))
                })
                .collect::<FxHashMap<_, _>>(),
        }
    }
}

#[cfg(test)]
impl Automaton {
    /// Executes an automaton for a given sequence of bytes. Returns a vector of
    /// states (corresponding to the states of the run), a vector of bytes (the
    /// output of markers for this input), and a boolean indicating whether the
    /// run was stuck.
    pub(super) fn run(&self, input: &[u8]) -> (Vec<usize>, Vec<usize>, bool) {
        let mut iter = input.iter();
        let mut current_state = self.initial_state;
        let mut output = Vec::with_capacity(input.len());
        let mut states = Vec::with_capacity(input.len() + 1);
        let mut letter = iter.next();
        states.push(current_state);
        // Iterates over the letters of the input and moves accross the states
        // accordingly.
        while let Some(a) = letter {
            match self.transitions.get(&(current_state, *a)).copied() {
                // Interrupted run.
                None => return (states, Vec::new(), true),
                // The run goes on.
                Some((state, marker)) => {
                    current_state = state;
                    states.push(current_state);
                    output.push(marker);
                    letter = iter.next();
                }
            }
        }
        (states, output, false)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use itertools::Itertools;

    use crate::parsing::regex::{Regex, RegexInstructions};

    /// Tests whether a given regular expression accepts or rejects two sets of
    /// corresponding strings. Takes the alphabet size as a parameter to allow
    /// for more readable tests with a restricted byte alphabet.
    pub(crate) fn automaton_one_test(
        index: usize,
        alphabet_size: usize,
        regex: &Regex,
        accepted: &[(&[u8], &[usize])],
        rejected: &[&[u8]],
        print_automaton: bool,
    ) {
        accepted.iter().for_each(|(s,o)|
            assert!(s.len() == o.len(),
            "[test {index}] There is probably a typo in the tests vectors: the input ({:?}, length = {}) and the expected output ({:?}, length = {}) have different lengths.", 
            s, s.len(), o, o.len())
        );
        println!("\n\n** TEST no {index}\n** alphabet size = {alphabet_size}");
        let automaton = regex.to_automaton_param(alphabet_size);
        if print_automaton {
            println!("** automaton {:?}", automaton)
        }
        accepted.iter().for_each(|&(s,o)| {
            println!(
                "\n -> testing on input string \"{}\" (bytes: [{}])", String::from_utf8_lossy(s),
                s.iter().map(|b| b.to_string()).join(", ")
            );
            let (v,output,interrupted) = automaton.run(s);
            if interrupted {
                panic!("input was unexpectedly rejected after being stuck after {} transitions", v.len()-1)
            }
            else {
                let counter = v.len() - 1;
                let state = v[counter];
                let f = automaton.final_states.contains(&state);
                if f {
                    if o.len() == output.len() && o.iter().zip_eq(output.iter()).all(|(o1,o2)| o1 == o2) {
                        println!("... which is accepted and marked:\n{:?}\nas expected. The automaton reached the final state {} in {} transitions.", output, state, counter)
                    } else {
                        panic!("[test {index}]: the input {:?} is accepted as expected, but it is marked:\n{:?}\nwhereas the following markers were expected:\n{:?}\nThe automaton reached the final state {} in {} transitions.", s, output, o, state, counter)
                    }
                } else {
                    panic!("input was unexpectedly rejected (automaton run ended up in the non-final state {} after {} transitions)", state, counter)
                }
            }
        });
        rejected.iter().for_each(|&s| {
            println!(
                "\n -> testing on input string \"{}\" (bytes: [{}])", String::from_utf8_lossy(s),
                s.iter().map(|b| b.to_string()).join(", ")
            );
            let (v,output,interrupted) = automaton.run(s);
            if interrupted {
                println!("... which is rejected as expected (the automaton run was stuck after {} transitions).", v.len())
            } else {
                let counter = v.len() - 1;
                let state = v[counter];
                    let f = automaton.final_states.contains(&state);
                    if f {
                        panic!("input was unexpectedly accepted (reached final state {} after {} transitions and outputs {:?}).", state, counter, output)
                    } else {
                        println!("... which is rejected as expected (the automaton run ended up in the non-final state {} after {} transitions).", state, counter)
                    }
            }
        });
        println!(">> Test nb {index} is finished!\n==========");
    }

    #[test]
    fn automaton_test() {
        let zero: Regex = 0.into();
        let one: Regex = 1.into();
        let two: Regex = 2.into();

        let regex0 = one.clone();
        let accepted0: &[(&[u8], &[usize])] = &[(&[1], &[0])];
        let rejected0: &[&[u8]] = &[&[0], &[], &[0, 1], &[1, 1], &[2]];

        let regex1 = one.clone().terminated(two.clone());
        let accepted1: &[(&[u8], &[usize])] = &[(&[1, 2], &[0; 2])];
        let rejected1: &[&[u8]] = &[&[0], &[], &[0, 1], &[1, 1], &[1, 2, 0]];

        let regex2 = Regex::cat([one.clone(), two.clone().list(), zero.clone()]);
        let accepted2: &[(&[u8], &[usize])] = &[
            (&[1, 0], &[0; 2]),
            (&[1, 2, 0], &[0; 3]),
            (&[1, 2, 2, 0], &[0; 4]),
            (&[1, 2, 2, 2, 0], &[0; 5]),
        ];
        let rejected2: &[&[u8]] = &[&[0], &[], &[0, 1], &[1, 1], &[1, 0, 2], &[1, 2]];

        let regex3 = Regex::cat([
            one.clone(),
            two.clone().non_empty_list(),
            zero.clone().list(),
        ]);
        let accepted3: &[(&[u8], &[usize])] = &[
            (&[1, 2, 0], &[0; 3]),
            (&[1, 2], &[0; 2]),
            (&[1, 2, 2, 0], &[0; 4]),
            (&[1, 2, 2, 2, 0], &[0; 5]),
        ];
        let rejected3: &[&[u8]] = &[&[0], &[], &[0, 1], &[1, 0], &[1, 1], &[1, 0, 2], &[1, 2, 1]];

        let regex4 = one.clone().minus(one.clone());
        let accepted4: &[(&[u8], &[usize])] = &[];
        let rejected4: &[&[u8]] = &[&[0], &[], &[0, 1], &[1, 0], &[1, 1], &[1, 0, 2], &[1, 2]];

        let regex5 = Regex::any().minus(zero.clone().or(one.clone()).list());
        let accepted5: &[(&[u8], &[usize])] = &[
            (&[2], &[0]),
            (&[0, 2], &[0; 2]),
            (&[2, 1], &[0; 2]),
            (&[0, 2, 1], &[0; 3]),
            (&[0, 2, 2, 1, 2], &[0; 5]),
            (&[2, 1, 2, 0, 1, 1], &[0; 6]),
        ];
        let rejected5: &[&[u8]] = &[
            &[],
            &[1],
            &[0, 1],
            &[1, 1],
            &[0, 1, 1],
            &[0, 1, 0, 1, 1],
            &[1, 1, 1, 0, 1, 1],
        ];

        let regex6 = regex5
            .clone()
            .minus(Regex::any().minus(Regex::any_byte().minus(two.clone()).list()));
        let accepted6: &[(&[u8], &[usize])] = &[];
        let rejected6: &[&[u8]] = &[&[0], &[], &[0, 1], &[1, 0], &[1, 1], &[1, 0, 2], &[1, 2]];

        let regex7 = Regex::any_byte()
            .minus(Regex::byte_from([2]))
            .list()
            .minus(Regex::byte_from([0]));
        let accepted7: &[(&[u8], &[usize])] = &[
            (&[], &[]),
            (&[0, 1], &[0; 2]),
            (&[0, 0], &[0; 2]),
            (&[1, 0], &[0; 2]),
            (&[1, 1], &[0; 2]),
            (&[0, 1, 0, 1, 0], &[0; 5]),
        ];
        let rejected7: &[&[u8]] = &[
            &[0],
            &[2],
            &[0, 1, 2],
            &[1, 2],
            &[0, 2, 1],
            &[1, 1, 2, 1, 1],
            &[1, 1, 1, 0, 1, 2],
        ];

        let regex8 = one.clone().non_empty_list().mark_bytes([1], 1).separated_list(two.clone());
        let accepted8: &[(&[u8], &[usize])] = &[
            (&[], &[]),
            (&[1, 1], &[1, 1]),
            (&[1, 1, 2, 1, 1], &[1, 1, 0, 1, 1]),
            (&[1, 2, 1, 1, 1, 2, 1], &[1, 0, 1, 1, 1, 0, 1]),
            (&[1, 2, 1, 2, 1, 2, 1], &[1, 0, 1, 0, 1, 0, 1]),
        ];
        let rejected8: &[&[u8]] = &[
            &[0],
            &[2],
            &[0, 1, 2],
            &[1, 2],
            &[0, 2, 1],
            &[1, 1, 2, 2, 1, 1],
            &[1, 2, 1, 2, 1, 2, 0],
        ];

        // Tests with a small alphabet to debug automata constructions.
        let regex = [
            (regex0, accepted0, rejected0),
            (regex1, accepted1, rejected1),
            (regex2, accepted2, rejected2),
            (regex3, accepted3, rejected3),
            (regex4, accepted4, rejected4),
            (regex5, accepted5, rejected5),
            (regex6, accepted6, rejected6),
            (regex7, accepted7, rejected7),
            (regex8, accepted8, rejected8),
        ];
        regex.iter().enumerate().for_each(|(index, (regex, accepted, rejected))| {
            automaton_one_test(index, 3, regex, accepted, rejected, true)
        });
    }
}
