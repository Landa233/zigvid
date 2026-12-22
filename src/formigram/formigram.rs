use crate::barcodes::bar::Bar;
use std::{
    mem,
    ops::{Index, IndexMut},
};

type NodeId = (usize, usize);

pub struct Node {
    pub ancestors: Vec<NodeId>,
    pub children: Vec<NodeId>,
    pub visited: bool,
}
pub struct Formigram {
    pub nodes: Vec<Vec<Node>>,
}

impl Formigram {
    pub fn new(n_levels: usize) -> Self {
        let mut nodes = vec![];
        for _ in 0..n_levels {
            nodes.push(vec![]);
        }
        Formigram { nodes }
    }

    pub fn add_node(&mut self, id: NodeId, ancestors: Vec<NodeId>) {
        let (level, index) = id;
        if level >= self.nodes.len() {
            panic!(
                "Level {} exceeds the number of levels in the formigram",
                level
            );
        }

        if index != self.nodes[level].len() {
            panic!(
                "Index {} does not match the current length of nodes at level {}",
                index, level
            );
        }
        let node = Node {
            ancestors: ancestors.clone(),
            children: vec![],
            visited: false,
        };
        self.nodes[level].push(node);

        // Update ancestors for the new node
        for ancestor in &ancestors {
            let ancestor_node = self.nodes[ancestor.0].get_mut(ancestor.1);
            if let Some(ancestor_node) = ancestor_node {
                ancestor_node.children.push(id);
            } else {
                panic!(
                    "Ancestor node {:?} does not exist in the formigram",
                    ancestor
                );
            }
        }
    }

    pub fn merge_paths(&mut self, merge_root: NodeId) -> Vec<Bar> {
        debug_assert!(
            self[merge_root].ancestors.len() > 1,
            "Cannot merge paths with a single ancestor"
        );

        let mut bars = Vec::new();

        // The "base" node where everything merges
        let mut merge_target = merge_root;

        // Temporary storage for nodes we’ll connect upwards in each iteration
        let mut pending_children: Vec<NodeId> = Vec::new();

        // Current and next ancestor frontiers
        let mut current_ancestors: Vec<NodeId> = Vec::new();
        let mut next_ancestors: Vec<NodeId> = Vec::new();

        // --- Initialize the first ancestor frontier (the direct parents of the merge root) ---
        for ancestor in self[merge_root].ancestors.clone() {
            current_ancestors.push(ancestor);
            self[ancestor].children.clear();
            self[ancestor].visited = true;
        }

        let starting_level = merge_root.0;
        let mut current_level = starting_level;

        // --- Propagate upwards level by level until all branches have merged ---
        while current_ancestors.len() > 1 {
            current_level -= 1;

            // Pick a new node to attach merged children to
            let new_merge_target = current_ancestors[0];

            // Reconnect all accumulated children to the new merge target
            for child in pending_children.iter() {
                self.set_ancestor(new_merge_target, *child);
            }

            // Link this merge target upward
            self.set_ancestor(new_merge_target, merge_target);
            merge_target = new_merge_target;

            // Prepare the next level
            next_ancestors.clear();
            pending_children.clear();
            let mut disconnected_count = 0;

            // --- For each node in the current level’s ancestor frontier ---
            for &node in current_ancestors.iter() {
                if self[node].ancestors.is_empty() {
                    self[node].visited = false;
                    disconnected_count += 1;
                    continue;
                }

                let parent = self[node].ancestors[0];
                if self[parent].visited {
                    // Parent already seen ⇒ merge of two branches at this level
                    bars.push(Bar::OpenOpen(current_level, starting_level - 1));
                } else {
                    // First time we see this parent ⇒ mark and gather its unvisited children
                    self[parent].visited = true;

                    for &child in self[parent].children.iter() {
                        if !self[child].visited {
                            pending_children.push(child);
                        }
                    }

                    // This node has now been consumed
                    self[parent].children.clear();
                    next_ancestors.push(parent);
                }

                self[node].visited = false;
                self[node].ancestors.clear();
            }

            // --- Handle the case where all remaining branches ended at the same level
            if next_ancestors.is_empty() {
                for &node in current_ancestors.iter() {
                    self[node].visited = false;
                }
                disconnected_count -= 1;
            }
            for _ in 0..disconnected_count {
                bars.push(Bar::ClosedOpen(current_level, starting_level - 1));
            }

            // --- If we’ve converged to one ancestor, link and stop ---
            if next_ancestors.len() == 1 {
                self[next_ancestors[0]].visited = false;
                self[next_ancestors[0]].children = pending_children;
                self.set_ancestor(next_ancestors[0], merge_target);
                break;
            }

            // Continue the upward propagation
            current_ancestors = mem::take(&mut next_ancestors);
        }

        bars
    }

    /// Prune a terminal branch starting from `prune_root`.
    ///
    /// Assumes the branch above is a tree (each node has at most one ancestor).
    /// Walks upward until the first branching ancestor or the root, then emits the
    /// appropriate barcode interval.
    pub fn prune_branch(&mut self, prune_root: NodeId) -> Bar {
        debug_assert!(
            self[prune_root].children.is_empty(),
            "Can only prune a node with no children"
        );

        debug_assert!(
            self[prune_root].ancestors.len() <= 1,
            "Node must have exactly one ancestor"
        );

        let starting_level = prune_root.0;
        let mut current_level = starting_level;
        let mut node = prune_root;

        // Move upward as long as we’re in a linear chain (single ancestor)
        while self[node].ancestors.len() == 1 {
            current_level -= 1;
            let ancestor = self[node].ancestors[0];

            // If the ancestor has multiple children, the branch ends here
            if self[ancestor].children.len() > 1 {
                // Remove node from ancestor's children
                self[ancestor].children.retain(|&child| child != node);
                self[node].ancestors.clear();
                return Bar::OpenClosed(current_level + 1, starting_level);
            }

            node = ancestor;
        }

        Bar::ClosedClosed(current_level, starting_level)
    }

    // Careful, this sets the ancestor of child and extends the children list of parent
    #[inline(always)]
    pub fn set_ancestor(&mut self, parent_node: NodeId, child_node: NodeId) {
        debug_assert!(parent_node.0 == child_node.0 - 1);

        self[parent_node].children.push(child_node);
        self[child_node].ancestors = vec![parent_node];
    }

    pub fn to_barcodes(&mut self) -> Vec<Bar> {
        let mut barcodes = vec![];
        for level in 0..self.nodes.len() {
            for index in 0..self.nodes[level].len() {
                if self[(level, index)].ancestors.len() > 1 {
                    barcodes.extend(self.merge_paths((level, index)));
                }
                if self[(level, index)].children.is_empty() {
                    barcodes.push(self.prune_branch((level, index)));
                }
            }
        }

        return barcodes;
    }

    pub fn calculate_total_merge_split_mult(&self) -> usize {
        let mut total = 0;
        for level in 0..self.nodes.len() {
            for index in 0..self.nodes[level].len() {
                if self[(level, index)].ancestors.len() > 1 {
                    total += self[(level, index)].ancestors.len() - 1;
                }
                if self[(level, index)].children.len() > 1 {
                    total += self[(level, index)].children.len() - 1;
                }
            }
        }
        total
    }

    #[inline(always)]
    pub fn add_edge(&mut self, parent: NodeId, child: NodeId) {
        self[parent].children.push(child);
        self[child].ancestors.push(parent);
    }

    pub fn check_if_graph(&self) {
        for level in 0..self.nodes.len() {
            for index in 0..self.nodes[level].len() {
                let node_id = (level, index);

                for ancestor in self[node_id].ancestors.iter() {
                    // check if node_id is in the child list of ancestor
                    if !self[*ancestor].children.contains(&node_id) {
                        panic!(
                            "Node {:?} is not in the children of its ancestor {:?}",
                            node_id, ancestor
                        );
                    }
                }

                for child in self[node_id].children.iter() {
                    // check if ancestor is in the ancestor list of child
                    if !self[*child].ancestors.contains(&node_id) {
                        panic!(
                            "Node {:?} is not in the ancestors of its child {:?}",
                            node_id, child
                        );
                    }
                }
            }
        }
    }
}

// implement debug for NodeId
impl std::fmt::Debug for Formigram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for index in 0..self.nodes.len() {
            writeln!(f, "Level {}:\n---------------------------------", index)?;
            for (i, node) in self.nodes[index].iter().enumerate() {
                writeln!(f, "Node {:?}: {:?}", (index, i), node)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl std::fmt::Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ancestors: {:?}, children: {:?}, visited: {}",
            self.ancestors, self.children, self.visited
        )
    }
}

impl Index<NodeId> for Formigram {
    type Output = Node;

    fn index(&self, index: NodeId) -> &Self::Output {
        &self.nodes[index.0][index.1]
    }
}

impl IndexMut<NodeId> for Formigram {
    fn index_mut(&mut self, index: NodeId) -> &mut Self::Output {
        &mut self.nodes[index.0][index.1]
    }
}
