mod core;
use core::{Network, Neuron};

fn main() {
    // Simple demonstration: a two‑neuron feed‑forward chain.
    let n0 = Neuron::new(1.0, 1.0, 0); // threshold 1.0, no decay, no refractory
    let n1 = Neuron::new(1.0, 1.0, 0);
    let neurons = vec![n0, n1];

    // n0 → n1 with weight 1.2 (enough to trigger n1 after n0 spikes)
    let connections = vec![
        vec![(1, 1.2)], // from neuron 0 to neuron 1
        vec![],        // neuron 1 has no outgoing edges
    ];

    let mut net = Network::new(neurons, connections);

    // External current only to neuron 0 at step 0.
    let schedule = vec![
        vec![1.0, 0.0], // step 0
        vec![0.0, 0.0], // step 1
        vec![0.0, 0.0], // step 2
    ];

    let history = net.run(3, &schedule);
    // Expected spikes: step0 -> n0 spikes, step1 -> n1 spikes (due to weight), step2 -> none.
    assert_eq!(history[0], vec![true, false]);
    assert_eq!(history[1], vec![false, true]);
    assert_eq!(history[2], vec![false, false]);
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_neuron_basic_spike() {
        let mut neuron = Neuron::new(1.0, 1.0, 0);
        // First step: sub‑threshold input.
        assert!(!neuron.step(0.5));
        assert!((neuron.potential - 0.5).abs() < 1e-12);
        // Second step: enough to cross threshold.
        assert!(neuron.step(0.6));
        // After spike, potential should be reset.
        assert!((neuron.potential).abs() < 1e-12);
    }

    #[test]
    fn test_neuron_decay_and_refractory() {
        let mut neuron = Neuron::new(2.0, 0.5, 2); // decay 0.5, refractory 2 steps
        // Provide large input to cause spike.
        assert!(neuron.step(5.0));
        // Immediately after spike, refractory should be active.
        assert_eq!(neuron.refractory, 2);
        // Next step: refractory blocks spiking even with huge input.
        assert!(!neuron.step(10.0));
        assert_eq!(neuron.refractory, 1);
        // Third step: still refractory.
        assert!(!neuron.step(10.0));
        assert_eq!(neuron.refractory, 0);
        // Fourth step: refractory cleared, decay applied to residual potential (which is zero).
        assert!(!neuron.step(0.0));
        // Potential should stay zero because decay of zero is zero.
        assert!((neuron.potential).abs() < 1e-12);
    }

    #[test]
    fn test_two_neuron_propagation() {
        // Neuron 0 spikes on any input >=1.0, neuron 1 needs 1.0 to spike.
        let n0 = Neuron::new(1.0, 1.0, 0);
        let n1 = Neuron::new(1.0, 1.0, 0);
        let neurons = vec![n0, n1];
        // Connection weight 1.0 from 0 to 1.
        let connections = vec![vec![(1, 1.0)], vec![]];
        let mut net = Network::new(neurons, connections);

        // Step 0: external input only to neuron 0.
        let spikes0 = net.step(&[1.0, 0.0]);
        assert_eq!(spikes0, vec![true, false]);

        // Step 1: no external input; neuron 1 should receive weight from previous spike.
        let spikes1 = net.step(&[0.0, 0.0]);
        assert_eq!(spikes1, vec![false, true]);

        // Step 2: no further spikes.
        let spikes2 = net.step(&[0.0, 0.0]);
        assert_eq!(spikes2, vec![false, false]);
    }

    #[test]
    fn test_network_run_multiple_steps() {
        // Three neurons in a chain: 0 → 1 → 2.
        let neurons = vec![
            Neuron::new(1.0, 1.0, 0),
            Neuron::new(1.0, 1.0, 0),
            Neuron::new(1.0, 1.0, 0),
        ];
        let connections = vec![
            vec![(1, 1.0)], // 0 → 1
            vec![(2, 1.0)], // 1 → 2
            vec![],        // 2 has no outgoing edges
        ];
        let mut net = Network::new(neurons, connections);
        let schedule = vec![
            vec![1.0, 0.0, 0.0], // step 0: trigger neuron 0
            vec![0.0, 0.0, 0.0], // steps 1‑3: no external input
            vec![0.0, 0.0, 0.0],
            vec![0.0, 0.0, 0.0],
        ];
        let history = net.run(4, &schedule);
        assert_eq!(history[0], vec![true, false, false]); // neuron 0 spikes
        assert_eq!(history[1], vec![false, true, false]); // neuron 1 spikes
        assert_eq!(history[2], vec![false, false, true]); // neuron 2 spikes
        assert_eq!(history[3], vec![false, false, false]); // silence
    }

    #[test]
    fn test_zero_decay_neuron() {
        // Decay 0.0 forces potential to zero each step unless spiking.
        let mut neuron = Neuron::new(0.5, 0.0, 0);
        // First step: input below threshold, decay wipes it out.
        assert!(!neuron.step(0.4));
        assert!((neuron.potential).abs() < 1e-12);
        // Second step: large input triggers spike despite decay.
        assert!(neuron.step(1.0));
        // After spike, refractory cleared (none) and potential reset.
        assert!((neuron.potential).abs() < 1e-12);
    }
}