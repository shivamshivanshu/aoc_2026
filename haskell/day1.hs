import Data.List (sort, sortBy)
import Text.Read (readMaybe)

readInts :: FilePath -> IO (Maybe [Int])
readInts path = do
  contents <- readFile path
  pure (traverse readMaybe (lines contents))

base f xs = foldl (*) 1 $ map fst $ take 3 $ sortBy (\a b -> f compare (snd a) (snd b)) $ countFreq $ sort xs
  where
    countFreq [] = []
    countFreq (x : xs) = [(x, 1 + (length (takeWhile (== x) xs)))] ++ countFreq (dropWhile (== x) xs)

part1 = base flip
part2 = base id

main :: IO ()
main = do
  list <- readInts "input.txt"
  case list of
    Just ids -> print $ part2 ids
    Nothing -> putStrLn "Invalid Input"

