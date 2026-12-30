n = 0
2.times.map { Thread.new { 1_000_000.times { n += 1 } } }.each(&:join)
puts n
