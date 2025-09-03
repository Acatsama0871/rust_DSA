#[derive(Debug)]
struct TreeNode<T> {
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

impl<T> TreeNode<T>
where T: PartialOrd
{
    fn new(value: T) -> Box<Self> {
        Box::new(TreeNode { value, left: None, right: None })
    }

    fn search(root: &Option<Box<TreeNode<T>>>, target: T) -> bool {
        match root {
            None => false,
            Some(node) => {
                if target > node.value {
                    Self::search(&node.right, target)
                } else if target < node.value {
                    Self::search(&node.left, target)
                } else {
                    true
                }
            }
        }
    }

    fn insert(root: Option<Box<TreeNode<T>>>, value: T) -> Option<Box<TreeNode<T>>>
    {
        match root {
            None => Some(Self::new(value)),
            Some(mut node) => {
                if value > node.value {
                    node.right = Self::insert(node.right, value)
                } else {
                    node.left = Self::insert(node.left, value)
                }
                Some(node)
            }
        }
    }

}

fn main() {
}
