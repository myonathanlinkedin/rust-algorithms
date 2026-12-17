pub struct Neuron {
    /// Current membrane potential.
    pub potential: f64,
    /// Firing threshold.
    pub threshold: f64,
    /// Decay factor applied each step (0.0 ..= 1.0).
    pub decay: f64,
    /// Remaining steps in refractory period.
    pub refractory: usize,
    /// Fixed refractory length after a spike.
    pub refractory_period: usize,

}

impl Neuron {
    /// Create a new neuron.
    ///
    /// * `threshold` – membrane potential needed to emit a spike.
    /// * `decay` – multiplicative decay applied after each integration step.
    /// * `refractory_period` – number of steps the neuron stays silent after a spike.
    pub fn new(threshold: f64, decay: f64, refractory_period: usize) -> Self {
        Self {
            potential: 0.0,
            threshold,
            decay,
            refractory: 0,
            refractory_period,
        }
    }

    /// Perform one simulation step.
    ///
    /// Returns `true` if the neuron spikes during this step.
    /// `input` is the total current injected this step (external + synaptic).
    pub fn step(&mut self, input: f64) -> bool {
        if self.refractory > 0 {
            self.refractory -= 1;
            self.potential = 0.0;
            return false;
        }

        // Integrate incoming current.
        self.potential += input;
        // Apply exponential decay.
        self.potential *= self.decay;

        if self.potential >= self.threshold {
            // Spike!
            self.potential = 0.0;
            self.refractory = self.refractory_period;
            true
        } else {
            false
        }
    }
}

pub struct Network {
    /// All neurons in the network.
    pub neurons: Vec<Neuron>,
    /// Directed weighted connections.
    ///
    /// `connections[src][i] = (dst, weight)`.
    pub connections: Vec<Vec<(usize, f64)>>,

}

impl Network {
    /// Build a network from neurons and adjacency lists.
    ///
    /// The length of `connections` must equal `neurons.len()`.
    pub fn new(neurons: Vec<Neuron>, connections: Vec<Vec<(usize, f64)>>) -> Self {
        assert_eq!(neurons.len(), connections.len());
        Self { neurons, connections }
    }

    /// Execute a single simulation step.
    ///
    /// `external_inputs` supplies a current for each neuron (e.g., sensory input).
    /// Returns a vector indicating which neurons spiked this step.
    pub fn step(&mut self, external_inputs: &[f64]) -> Vec<bool> {
        assert_eq!(external_inputs.len(), self.neurons.len());

        // First pass: compute spikes based on current potentials and external input.
        let mut spikes = vec![false; self.neurons.len()];
        for (idx, neuron) in self.neurons.iter_mut().enumerate() {
            spikes[idx] = neuron.step(external_inputs[idx]);
        }

        // Second pass: propagate spikes to target neurons.
        let mut pending = vec![0.0_f64; self.neurons.len()];
        for (src, &spiked) in spikes.iter().enumerate() {
            if spiked {
                for &(dst, weight) in &self.connections[src] {
                    pending[dst] += weight;
                }
            }
        }

        // Apply pending synaptic currents directly to membrane potentials.
        for (idx, add) in pending.iter().enumerate() {
            if *add != 0.0 {
                self.neurons[idx].potential += add;
            }
        }

        spikes
    }

    /// Run the network for `steps` time steps.
    ///
    /// `external_schedule[t][i]` is the external current injected into neuron `i`
    /// at step `t`. If the schedule is shorter than `steps`, missing rows are treated
    /// as zero input.
    ///
    /// Returns a vector of spike vectors, one per step.
    pub fn run(&mut self, steps: usize, external_schedule: &[Vec<f64>]) -> Vec<Vec<bool>> {
        let mut history = Vec::with_capacity(steps);
        for t in 0..steps {
            let inputs = if t < external_schedule.len() {
                &external_schedule[t][..]
            } else {
                // Zero input for all neurons.
                &vec![0.0_f64; self.neurons.len()][..]
            };
            let spikes = self.step(inputs);
            history.push(spikes);
        }
        history
    }
}