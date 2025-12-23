#[derive(Clone, Debug)]
struct Node<T: Ord> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T: Ord> Node<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: value,
            left: None,
            right: None,
        }
    }

    pub fn insert(&mut self, val: T) {
        if val < self.value {
            match &mut self.left {
                Some(node) => node.insert(val),
                None => self.left = Some(Box::new(Node::new(val))),
            }
        } else {
            match &mut self.right {
                Some(node) => node.insert(val),
                None => self.right = Some(Box::new(Node::new(val))),
            }
        }
    }

    pub fn find(&self, val: T) -> Option<&Node<T>> {
        if self.value == val {
            Some(self)
        } else if val < self.value {
            self.left.as_ref()?.find(val)
        } else {
            self.right.as_ref()?.find(val)
        }
    }

    pub fn exists(&self, val: T) -> bool {
        self.find(val).is_some()
    }

    pub fn height(&self) -> usize {
        let left_height = self.left.as_ref().map_or(0, |n| n.height());
        let right_height = self.right.as_ref().map_or(0, |n| n.height());

        1 + left_height.max(right_height)
    }

    pub fn remove(&mut self, val: T) -> Result<T, ()>
    where
        T: Clone,
    {
        match val.cmp(&self.value) {
            std::cmp::Ordering::Equal => match (&mut self.left, &mut self.right) {
                (None, None) => Err(()),
                (Some(_), None) => {
                    let left = self.left.take().unwrap();
                    *self = *left;
                    Ok(val)
                }
                (None, Some(_)) => {
                    let right = self.right.take().unwrap();
                    *self = *right;
                    Ok(val)
                }
                (Some(_), Some(_)) => {
                    self.value = Self::remove_min(&mut self.right).unwrap();
                    Ok(val)
                }
            },
            std::cmp::Ordering::Greater => {
                if let Some(right) = &mut self.right {
                    if right.value == val {
                        self.right = Self::remove_helper(self.right.take());
                        Ok(val)
                    } else {
                        right.remove(val)
                    }
                } else {
                    Err(())
                }
            }
            std::cmp::Ordering::Less => {
                if let Some(left) = &mut self.left {
                    if left.value == val {
                        self.left = Self::remove_helper(self.left.take());
                        Ok(val)
                    } else {
                        left.remove(val)
                    }
                } else {
                    Err(())
                }
            }
        }
    }

    fn remove_helper(node: Option<Box<Node<T>>>) -> Option<Box<Node<T>>>
    where
        T: Clone,
    {
        node.and_then(|mut n| match (n.left.take(), n.right.take()) {
            (None, None) => None,
            (Some(left), None) => Some(left),
            (None, Some(right)) => Some(right),
            (Some(left), Some(right)) => {
                n.left = Some(left);
                n.right = Some(right);
                n.value = Self::remove_min(&mut n.right).unwrap();
                Some(n)
            }
        })
    }

    fn remove_min(node: &mut Option<Box<Node<T>>>) -> Option<T>
    where
        T: Clone,
    {
        if let Some(n) = node {
            if n.left.is_none() {
                let val = n.value.clone();
                *node = n.right.take();
                Some(val)
            } else {
                Self::remove_min(&mut n.left)
            }
        } else {
            None
        }
    }

    pub fn into_vec(self) -> Vec<T> {
        let mut vec = vec![];

        if let Some(left) = self.left {
            vec.extend(left.into_vec());
        }

        vec.push(self.value);

        if let Some(right) = self.right {
            vec.extend(right.into_vec());
        }
        vec
    } 
}

pub struct SortedIter<'a, T: Ord> {
    stack: Vec<&'a Node<T>>,
}

impl<'a, T: Ord> SortedIter<'a, T> {
    fn new(root: Option<&'a Box<Node<T>>>) -> Self {
        let mut iter = SortedIter { stack: Vec::new() };
        iter.push_left(root);
        iter
    }

    fn push_left(&mut self, mut node: Option<&'a Box<Node<T>>>) {
        while let Some(n) = node {
            self.stack.push(n);
            node = n.left.as_ref();
        }
    }
}

impl<'a, T: Ord> Iterator for SortedIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(node) = self.stack.pop() {
            self.push_left(node.right.as_ref());
            Some(&node.value)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug)]
pub struct BSTree<T: Ord> {
    root: Option<Box<Node<T>>>,
    size: usize,
}

impl<T: Ord + Clone> BSTree<T> {
    pub fn new() -> Self {
        Self {
            root: None,
            size: 0,
        }
    }

    pub fn insert(&mut self, val: T) {
        match &mut self.root {
            Some(root) => root.insert(val),
            None => self.root = Some(Box::new(Node::new(val))),
        }
        self.size += 1;
    }

    pub fn remove(&mut self, val: T) -> Result<T, ()> {
        if let Some(root) = &mut self.root {
            if root.value == val {
                let old_value = root.value.clone();
                self.root = Node::remove_helper(self.root.take());
                self.size -= 1;
                Ok(old_value)
            } else {
                if let Ok(value) = root.remove(val) {
                    self.size -= 1;
                    Ok(value)
                } else {
                    Err(())
                }
            }
        } else {
            Err(())
        }
    }

    pub fn find(&self, val: T) -> Option<&Node<T>> {
        self.root.as_ref()?.find(val)
    }

    pub fn height(&self) -> usize {
        self.root.as_ref().map_or(0, |n| n.height())
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    pub fn into_vec(self) -> Vec<T> {
        self.root.map_or(vec![], |node| node.into_vec())
    }
    
    pub fn iter(&self) -> SortedIter<T> {
        SortedIter::new(self.root.as_ref())
    }
}

impl<T: Ord + Clone> Extend<T> for BSTree<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        iter.into_iter().for_each(move |elem| {
            self.insert(elem);
        })
    }
}

impl<T: Ord + Clone> FromIterator<T> for BSTree<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut tree = BSTree::<T>::new();
        tree.extend(iter);
        tree
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_and_empty() {
        let tree: BSTree<i32> = BSTree::new();
        assert!(tree.is_empty());
        assert_eq!(tree.size(), 0);
        assert_eq!(tree.height(), 0);
    }

    #[test]
    fn test_insert_and_find() {
        let mut tree = BSTree::new();

        tree.insert(10);
        assert!(!tree.is_empty());
        assert_eq!(tree.size(), 1);
        assert!(tree.find(10).is_some());

        tree.insert(5);
        tree.insert(15);
        tree.insert(3);
        tree.insert(7);

        assert_eq!(tree.size(), 5);
        assert!(tree.find(10).is_some());
        assert!(tree.find(5).is_some());
        assert!(tree.find(15).is_some());
        assert!(tree.find(3).is_some());
        assert!(tree.find(7).is_some());
        assert!(tree.find(99).is_none());
    }

    #[test]
    fn test_height() {
        let mut tree = BSTree::new();

        tree.insert(10);
        assert_eq!(tree.height(), 1);

        tree.insert(5);
        tree.insert(15);
        assert_eq!(tree.height(), 2);
    }

    #[test]
    fn test_remove_cases() {
        let mut tree = BSTree::new();
        tree.insert(10);
        tree.insert(5);
        tree.insert(15);
        tree.insert(3);
        tree.insert(12);
        tree.insert(20);

        assert_eq!(tree.remove(3), Ok(3));
        assert!(tree.find(3).is_none());
        assert_eq!(tree.size(), 5);

        tree.insert(4);
        assert_eq!(tree.remove(5), Ok(5));
        assert!(tree.find(5).is_none());
        assert!(tree.find(4).is_some());

        assert_eq!(tree.remove(15), Ok(15));
        assert!(tree.find(15).is_none());
        assert!(tree.find(12).is_some());
        assert!(tree.find(20).is_some());

        assert_eq!(tree.remove(10), Ok(10));
        assert!(tree.find(10).is_none());

        assert_eq!(tree.remove(99), Err(()));
    }

    #[test]
    fn test_duplicates() {
        let mut tree = BSTree::new();
        tree.insert(10);
        tree.insert(10);
        tree.insert(10);

        assert_eq!(tree.size(), 3);
    }

    #[test]
    fn test_ops() {
        let mut tree = BSTree::new();

        for val in [50, 30, 70, 20, 40, 60, 80] {
            tree.insert(val);
        }

        assert_eq!(tree.size(), 7);
        assert_eq!(tree.height(), 3);

        assert_eq!(tree.remove(20), Ok(20));
        assert_eq!(tree.remove(30), Ok(30));

        assert_eq!(tree.size(), 5);
        assert!(tree.find(20).is_none());
        assert!(tree.find(30).is_none());
        assert!(tree.find(50).is_some());
        assert!(tree.find(70).is_some());
    }
    #[test]
    fn test_extend() {
        let mut tree = BSTree::from_iter(vec![10, 5, 15, 20, 14, 3, 6].into_iter());
        assert!(vec![10, 5, 15, 20, 14, 3, 6].into_iter().all(|num| tree.find(num).is_some()));
        assert_eq!(tree.size(), 7);
        
        tree.extend(vec![100, 99, 50, -1]);
        assert!(vec![100, 99, 50, -1].into_iter().all(|num| tree.find(num).is_some()));
        assert_eq!(tree.size(), 11);
        
    }
    #[test]
    fn test_into_vec() {
        let mut _tree = BSTree::from_iter(vec![10, 5, 15, 20, 14, 3, 6].into_iter());
        let vec = _tree.into_vec();
        
        assert!(vec![10, 5, 15, 20, 14, 3, 6].into_iter().all(|num| vec.contains(&num)));
    }
    
    #[test]
    fn test_iter() {
        let tree =BSTree::from_iter(vec![10, 5, 15, 20, 14, 3, 6].into_iter());
        let mut curr = i32::MIN;
        for num in tree.iter() {
            assert!(*num > curr);
            curr = *num;
        }
    }

    #[test]
    #[should_panic]
    fn test_unwrap_on_empty() {
        let tree: BSTree<i32> = BSTree::new();
        tree.find(10).unwrap();
    }
}
