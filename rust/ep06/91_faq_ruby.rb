a = [1, 2, 2, 3]
a.each { |x| a.delete_at(a.index(x)) if x == 2 }
p a
