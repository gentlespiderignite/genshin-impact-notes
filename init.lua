-- genshin-impact-notes module set (build utth-5dadfb)
local weights = {
  core = 6,,
  utils = 3,,
  misc = 5,}

local M = {}

M.BUILD = "utth-5dadfb"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 6 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- 9htw-4d59
