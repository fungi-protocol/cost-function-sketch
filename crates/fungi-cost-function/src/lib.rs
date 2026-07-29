use std::{collections::HashSet, time::Instant};

use concurrent_psbt::tx::UnorderedPsbt;
use psbt_v2::v2::Psbt;

/**
 * Queue: payment obligations either incoming or outgoing.
 * Deadline (time priority).
 * Amount in sat
 * Address to send to
 *
 * Elements of scheduling: spend this coin, create this coin. TxIn | TxOut.
 *
 * outcomes: one atomic set of elements. i.e these coins should be spent and these should be created
 * bundles of elements are
 *
 * Some outcomes must happen together otherwise must not.
 * The condition is general wether or not they are linkable.
 *
 * Fee rates, peer avaialbility, deadlines looming.
 *
 * queue entry: unordered psbt with deadline + metadata about constraints
 */

/// An Intent is something that the user wants to happen, which can be realized in potentially more than one way.
pub enum Intent {
    // BIP 321 or similar, may or may not be handled in fungi protocol
    PaymentRequest(FixedPaymentInstructions), // bitcoin-payment-instructions crate

    /// Implies net-settlement in a funcgi session
    Interactive(PeerIdentity, Amount), // fungi native interactive payment

    /// consensus level state transition a user wants to see happen.
    /// this unordered PSBT may be imbalanced (e.g. just a TxOut, or a TxIn without any change output)
    OnChain(UnorderedPsbt),
}

// FIXME this name is very shitty
struct IntentPolicy {
    inner: Intent,

    /// time elements and payoff associated with acting at those times
    payoff_curve: Vec<(Instant, bitcoin::Amount)>,

    /// If you are coming up to a deadline are you willing to sacrifice privacy to make this payment. This can be interperted in different ways (e.g linking this payment output with others)
    always_make_private: bool,
}

/// An outcome is a potential realization of one or more [`Intent`]s.
pub struct Outcome(HashSet<IntentPolicy>)

// Pipeline:
// Get the powerset of outcomes
// Refine over the set of outcomes
// collect tree of mutually exclusive actions we can take. Satifiying sets of outcomes
// Result of the sequence => you simulate the result of the action and get the delta wallet state.
// Given we have a tree of actions, the cost function will pick the least costly branch and will assign timestamp to execute
// Unless new information is presented.
// Generating the tree is combinatorical explosion.
// 1. Approx. optimization. Random sampling
// 2. Brute force systmatically go thru the space and order it.
// Feed into cost function -> pos or negative satoshis score

/// Actions: wait (valuig the oppurtunity of doing something else) vs unilateral vs interactive batch
///
///
/// Waiting has a negative cost associated with it because it has a potential positive pay off
///
pub enum Actions {
    Wait(Duration),

    /// Ready to be signed and broadcasted unilaterally
    /// Picked off the queue and deemeed neccecary by cost function
    /// Fallback action. Always terminal
    /// These psbts must be fully balanced (i.e. paying the "right" amount of fees, change has been allocated as necessary, etc)
    /// FIXME do we need to be able to represnet Psbt or just UnorderedPsbt? (use case: ordinals? yechchh)
    Unilateral(enum { UnorderedPsbt, Psbt }),

    /// TODO: break this down into the individual actions that may be taken
    /// (initiate session, add input,add output, send message to peer (e.g.
    /// payment confirmed))
    Interactive(todo!()),
}

/// All the information the wallet has about what the user wants to do.
struct Queue(HashSet<IntentPolicy>);

// A sequence is a path down the decision tree. We want to calculate the payoff of the leaf of the tree
// Wrose and best case score for each outcome.
// With the score of the outocme at the leaf of the tree, given that we can statisfy an outcome
// expectation cost models the uncertainty of how much infermation you may obtian from other parties.
struct SequenceOfActions(HashSet<Actions>);

// Given the queue we wan tto generate the seq of outcomes

// N-ary desc tree. Leaves are repr as empty choices
pub enum DecisionTree {
    Step(Action, DecisionTree)
    Choice(HashSet<DecisionTree>)
}

impl DecisionTree {
    pub fn step(action: Action, next: DecisionTree) {
        DecisionTree::Step(action, next)
    }

    pub fn choice(choices: IntoIterator<DecisionTree> {
        DecisionTree::Choice(choices.collect())
    }

    pub fn no_further_action() -> DecisionTree {
        DecisionTree::Choice(HashSet::empty())
    }
}

