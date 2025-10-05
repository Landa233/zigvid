use crate::barcodes::bar::Bar;
use std::ops::{Index, IndexMut};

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
        // VALIDATE THAT IT IS STILL A FORMIGRAM AFTER ADDING THE NODE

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

        let mut barcodes = vec![];

        let mut b1 = merge_root;

        let mut children: Vec<(usize, usize)> = vec![];
        let mut anc2: Vec<(usize, usize)> = vec![];

        for anc in self[merge_root].ancestors.clone() {
            anc2.push(anc);
            self[anc].children.clear();
            self[anc].visited = true;
        }

        let starting_level = merge_root.0;
        let mut current_level = starting_level;

        let mut anc1 = anc2;

        while anc1.len() > 1 {
            current_level -= 1;

            let b2 = anc1[0];

            for child in children.iter() {
                self.set_ancestor(b2, *child);
            }

            self.set_ancestor(b2, b1);
            b1 = b2;

            anc2 = vec![];
            children = vec![];
            let mut counter = 0;

            for node in anc1.iter() {
                if self[*node].ancestors.is_empty() {
                    counter += 1;
                    continue;
                }

                let anc_id = self[*node].ancestors[0];
                if self[anc_id].visited {
                    barcodes.push(Bar::OpenOpen(current_level, starting_level - 1));
                } else {
                    self[anc_id].visited = true;

                    for child in self[anc_id].children.iter() {
                        if !self[*child].visited {
                            children.push(*child);
                        }
                    }

                    self[anc_id].children.clear();

                    anc2.push(anc_id);
                }
                self[*node].visited = false;
                self[*node].ancestors.clear();
            }

            if anc2.is_empty() {
                for node in anc1.iter() {
                    self[*node].visited = false;
                }
                counter -= 1;
            }
            for _ in 0..counter {
                barcodes.push(Bar::ClosedOpen(current_level, starting_level - 1));
            }

            if anc2.len() == 1 {
                self[anc2[0]].visited = false;
                self[anc2[0]].children = children;
                self.set_ancestor(anc2[0], b1);
                break;
            }

            anc1 = anc2;
        }

        barcodes
    }

    // Assumption: #anc == 1, if this is not the case, a merging operation
    // should be performed first.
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

        let mut current_node = prune_root;

        while self[current_node].ancestors.len() == 1 {
            current_level -= 1;
            let ancestor = self[current_node].ancestors[0];

            if self[ancestor].children.len() > 1 {
                // remove current_node from ancestor's children
                self[ancestor]
                    .children
                    .retain(|&child| child != current_node);
                self[current_node].ancestors.clear();
                return Bar::OpenClosed(current_level + 1, starting_level);
            }

            current_node = ancestor;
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
