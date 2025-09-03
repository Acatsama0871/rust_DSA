use std::fmt;

#[derive(Clone)]
struct TreeNode<T> {
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

impl<T> fmt::Debug for TreeNode<T>
where
    T: fmt::Debug + fmt::Display + Clone,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Build the tree into a vector of strings (each string is a line)
        fn build_lines<T: fmt::Display + Clone>(node: &TreeNode<T>) -> Vec<String> {
            let value_str = format!("{}", node.value);
            let value_len = value_str.len();

            // Get lines for children
            let left_lines = if let Some(ref left) = node.left {
                build_lines(left)
            } else {
                vec![]
            };

            let right_lines = if let Some(ref right) = node.right {
                build_lines(right)
            } else {
                vec![]
            };

            // Calculate widths
            let left_width = if left_lines.is_empty() {
                0
            } else {
                left_lines[0].len()
            };
            let right_width = if right_lines.is_empty() {
                0
            } else {
                right_lines[0].len()
            };

            // Merge children lines
            let mut result = Vec::new();

            // Add the root value line
            let padding_left = left_width;
            let mut root_line = " ".repeat(padding_left);
            root_line.push_str(&value_str);
            result.push(root_line.clone());

            // Add connection lines if there are children
            if node.left.is_some() || node.right.is_some() {
                let mut connection_line = " ".repeat(padding_left);

                if node.left.is_some() && node.right.is_some() {
                    // Both children: draw ┌─┴─┐
                    let left_pos = left_width / 2;
                    let right_pos = padding_left + value_len + (right_width / 2);
                    let mut chars: Vec<char> = " ".repeat(right_pos + 1).chars().collect();

                    chars[left_pos] = '┌';
                    for i in (left_pos + 1)..padding_left {
                        chars[i] = '─';
                    }
                    chars[padding_left] = '┴';
                    for i in (padding_left + 1)..right_pos {
                        chars[i] = '─';
                    }
                    chars[right_pos] = '┐';
                    connection_line = chars.iter().collect();
                } else if node.left.is_some() {
                    // Only left child: draw ┌──┘
                    let left_pos = left_width / 2;
                    let mut chars: Vec<char> = connection_line.chars().collect();
                    if left_pos < chars.len() {
                        chars[left_pos] = '┌';
                        for i in (left_pos + 1)..padding_left.min(chars.len()) {
                            chars[i] = '─';
                        }
                        if padding_left < chars.len() {
                            chars[padding_left] = '┘';
                        }
                    }
                    connection_line = chars.iter().collect();
                } else if node.right.is_some() {
                    // Only right child: draw └──┐
                    let right_pos = padding_left + value_len + (right_width / 2);
                    let mut chars: Vec<char> = " ".repeat(right_pos + 1).chars().collect();
                    chars[padding_left] = '└';
                    for i in (padding_left + 1)..right_pos {
                        chars[i] = '─';
                    }
                    chars[right_pos] = '┐';
                    connection_line = chars.iter().collect();
                }

                result.push(connection_line);

                // Merge children lines
                let max_lines = left_lines.len().max(right_lines.len());
                for i in 0..max_lines {
                    let left_part = if i < left_lines.len() {
                        left_lines[i].clone()
                    } else {
                        " ".repeat(left_width)
                    };

                    let right_part = if i < right_lines.len() {
                        right_lines[i].clone()
                    } else {
                        "".to_string()
                    };

                    let spacing = " ".repeat(value_len);
                    result.push(format!("{}{}{}", left_part, spacing, right_part));
                }
            }

            result
        }

        let lines = build_lines(self);
        for line in lines {
            writeln!(f, "{}", line)?;
        }
        Ok(())
    }
}

impl<T> TreeNode<T>
where
    T: PartialOrd + Clone,
{
    fn new(value: T) -> Box<Self> {
        Box::new(TreeNode {
            value,
            left: None,
            right: None,
        })
    }
}
fn search<T>(root: &Option<Box<TreeNode<T>>>, target: T) -> bool
where
    T: PartialOrd
{
    match root {
        None => false,
        Some(node) => {
            if target > node.value {
                search(&node.right, target)
            } else if target < node.value {
                search(&node.left, target)
            } else {
                true
            }
        }
    }
}

fn insert<T>(root: Option<Box<TreeNode<T>>>, value: T) -> Option<Box<TreeNode<T>>>
where
    T: PartialOrd + Clone
{
    match root {
        None => Some(TreeNode::new(value)),
        Some(mut node) => {
            if value > node.value {
                node.right = insert(node.right, value)
            } else {
                node.left = insert(node.left, value)
            }
            Some(node)
        }
    }
}

fn min_node<T>(root: &Option<Box<TreeNode<T>>>) -> Option<&Box<TreeNode<T>>>
where
    T: PartialOrd
{
    match root {
        None => None,
        Some(node) => {
            let mut curr = node;
            while let Some(ref left) = curr.left {
                curr = left;
            }
            Some(curr)
        }
    }
}

fn remove<T>(root: Option<Box<TreeNode<T>>>, value: T) -> Option<Box<TreeNode<T>>>
where
    T: PartialOrd + Clone
{
    match root {
        None => None,
        Some(mut node) => {
            if value > (&node).value {
                node.right = remove(node.right, value);
                Some(node)
            } else if value < (&node).value {
                node.left = remove(node.left, value);
                Some(node)
            } else {
                match (node.left, node.right) {
                    (None, None) => None,
                    (Some(left), None) => Some(left),
                    (None, Some(right)) => Some(right),
                    (Some(left), Some(right)) => {
                        let min_value = min_node(&Some(right.clone())).unwrap().value.clone();
                        node.value = min_value.clone();
                        node.left = Some(left);
                        node.right = remove(Some(right), min_value);
                        Some(node)
                    }
                }
            }
        }
    }
}

fn main() {
    let mut root = None;

    root = insert(root, 5);
    root = insert(root, 3);
    root = insert(root, 8);
    root = insert(root, 2);
    root = insert(root, 4);
    root = insert(root, 7);
    root = insert(root, 9);
    root = insert(root, 1);
    root = insert(root, 6);

    println!("Tree structure: {:?}\n", root);

    println!("--- Search Operations ---");
    println!("Search for 4: {}", search(&root, 4));
    println!("Search for 10: {}", search(&root, 10));

    // Test removal
    println!("\n--- Remove Operations ---");

    println!("\nRemoving 1 (leaf):");
    root = remove(root, 1);
    if let Some(ref tree) = root {
        println!("{:?}", tree);
    }

    println!("Removing 9 (one child):");
    root = remove(root, 9);
    if let Some(ref tree) = root {
        println!("{:?}", tree);
    }

    println!("Removing 3 (two children):");
    root = remove(root, 3);
    if let Some(ref tree) = root {
        println!("{:?}", tree);
    }

    println!("Removing 5 (root):");
    root = remove(root, 5);
    if let Some(ref tree) = root {
        println!("{:?}", tree);
    }
}
