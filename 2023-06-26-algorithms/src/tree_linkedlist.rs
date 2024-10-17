use crate::tree::Tree;

pub struct TreeNode<T> {
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

pub struct LinkedListBinaryTree<T> {
    root: Option<Box<TreeNode<T>>>,
}

impl<T: std::cmp::PartialOrd> Tree<T> for LinkedListBinaryTree<T> {
    fn new() -> Self {
        LinkedListBinaryTree { root: None }
    }

    fn insert(&mut self, value: T) {
        // todo!()
        let mut cursor = &mut self.root;
        loop {
            match cursor {
                None => {
                    let new_node = Box::new(TreeNode {
                        value,
                        left: None,
                        right: None,
                    });
                    self.root = Some(new_node);
                    break;
                }
                Some(node) => {
                    if value < node.value {
                        cursor = &mut node.left;
                    } else {
                        cursor = &mut node.right;
                    }
                }
            }
        }
    }

    fn remove(&mut self, value: T) {
        todo!()
    }

    fn find(&self, value: T) -> Option<T> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::tree::Tree;
    use crate::tree_linkedlist::LinkedListBinaryTree;

    struct Person {
        name: String,
        age: u8,
    }

    impl std::cmp::PartialOrd for Person {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            self.age.partial_cmp(&other.age)
        }
    }

    #[test]
    fn test_1() {}
}
