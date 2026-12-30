# Held-out replay

Recorded real-model data from [AlpacaEval](data.md). Quality is mean judge score. Simulated costs are mean units per call (1 mini, 10 pro). No cache. Each random column is the exact expectation over assignments with the same number of pro calls in that row and subset. Differences are policy minus random.

Intervals are percentile 95% intervals from 2,000 paired cluster bootstrap samples, recomputing the mix each time. The matched oracle assigns the best gains up to the classifier budget separately within each draw. Intervals condition on the fitted policy and exclude judge and training uncertainty. Category slices use the first matching task keyword in offline/evaluate.py. They and the threshold sweep are exploratory without multiplicity adjustment. The primary classifier row uses the frozen validation threshold and premium uncertainty band.

## All 159 prompts in 159 groups

Policy | Pro calls | Cost units | Quality | Matched random | Difference
---|---:|---:|---:|---:|---:
cheap | 0 | 1.0000 [1.0000, 1.0000] | 0.3977 [0.3312, 0.4615] | 0.3977 [0.3312, 0.4615] | 0.0000 [0.0000, 0.0000]
premium | 159 | 10.0000 [10.0000, 10.0000] | 0.4542 [0.3899, 0.5189] | 0.4542 [0.3899, 0.5189] | 0.0000 [0.0000, 0.0000]
rules | 69 | 4.9057 [4.2264, 5.5849] | 0.3996 [0.3334, 0.4663] | 0.4222 [0.3645, 0.4800] | -0.0226 [-0.0537, 0.0081]
classifier | 73 | 5.1321 [4.4528, 5.8113] | 0.4411 [0.3752, 0.5043] | 0.4236 [0.3660, 0.4816] | 0.0174 [-0.0139, 0.0475]
classifier 0.4 | 154 | 9.7170 [9.4340, 9.9434] | 0.4449 [0.3814, 0.5097] | 0.4524 [0.3893, 0.5164] | -0.0075 [-0.0211, 0.0011]
classifier 0.5 | 130 | 8.3585 [7.7925, 8.9245] | 0.4588 [0.3946, 0.5240] | 0.4439 [0.3837, 0.5071] | 0.0149 [-0.0115, 0.0403]
classifier 0.6 | 81 | 5.5849 [4.9057, 6.2642] | 0.4334 [0.3690, 0.4951] | 0.4265 [0.3695, 0.4846] | 0.0069 [-0.0237, 0.0378]
classifier 0.7 | 65 | 4.6792 [4.0000, 5.3585] | 0.4389 [0.3724, 0.5035] | 0.4208 [0.3621, 0.4784] | 0.0181 [-0.0121, 0.0479]
classifier 0.8 | 14 | 1.7925 [1.4528, 2.1887] | 0.4166 [0.3499, 0.4807] | 0.4027 [0.3398, 0.4648] | 0.0139 [-0.0062, 0.0347]
classifier 0.9 | 2 | 1.1132 [1.0000, 1.2830] | 0.4014 [0.3354, 0.4658] | 0.3984 [0.3325, 0.4622] | 0.0030 [0.0000, 0.0076]
oracle at classifier mix | 73 | 5.1321 [4.4528, 5.8113] | 0.5478 [0.4820, 0.6142] | 0.4236 [0.3660, 0.4816] | 0.1241 [0.1030, 0.1469]
oracle unconstrained | 85 | 5.8113 [5.1321, 6.4906] | 0.5478 [0.4824, 0.6144] | 0.4279 [0.3709, 0.4882] | 0.1199 [0.0972, 0.1424]

## explanation (65)

Policy | Pro calls | Cost units | Quality | Matched random | Difference
---|---:|---:|---:|---:|---:
cheap | 0 | 1.0000 [1.0000, 1.0000] | 0.3583 [0.2662, 0.4525] | 0.3583 [0.2662, 0.4525] | 0.0000 [0.0000, 0.0000]
premium | 65 | 10.0000 [10.0000, 10.0000] | 0.4636 [0.3681, 0.5581] | 0.4636 [0.3681, 0.5581] | 0.0000 [0.0000, 0.0000]
rules | 21 | 3.9077 [2.8000, 5.0154] | 0.3790 [0.2874, 0.4706] | 0.3923 [0.3063, 0.4773] | -0.0133 [-0.0554, 0.0284]
classifier | 47 | 7.5077 [6.5385, 8.4769] | 0.4353 [0.3412, 0.5284] | 0.4345 [0.3452, 0.5206] | 0.0008 [-0.0380, 0.0396]

## other (52)

Policy | Pro calls | Cost units | Quality | Matched random | Difference
---|---:|---:|---:|---:|---:
cheap | 0 | 1.0000 [1.0000, 1.0000] | 0.4277 [0.3088, 0.5468] | 0.4277 [0.3088, 0.5468] | 0.0000 [0.0000, 0.0000]
premium | 52 | 10.0000 [10.0000, 10.0000] | 0.4589 [0.3404, 0.5799] | 0.4589 [0.3404, 0.5799] | 0.0000 [0.0000, 0.0000]
rules | 19 | 4.2885 [3.2500, 5.5000] | 0.4248 [0.3024, 0.5478] | 0.4391 [0.3364, 0.5451] | -0.0143 [-0.0785, 0.0492]
classifier | 19 | 4.2885 [3.0769, 5.5000] | 0.4745 [0.3562, 0.5928] | 0.4391 [0.3376, 0.5476] | 0.0354 [-0.0227, 0.0944]

## technical (16)

Policy | Pro calls | Cost units | Quality | Matched random | Difference
---|---:|---:|---:|---:|---:
cheap | 0 | 1.0000 [1.0000, 1.0000] | 0.5200 [0.3095, 0.7410] | 0.5200 [0.3095, 0.7410] | 0.0000 [0.0000, 0.0000]
premium | 16 | 10.0000 [10.0000, 10.0000] | 0.4859 [0.2663, 0.6971] | 0.4859 [0.2663, 0.6971] | 0.0000 [0.0000, 0.0000]
rules | 10 | 6.6250 [4.3750, 8.8750] | 0.4232 [0.2081, 0.6386] | 0.4987 [0.2926, 0.6911] | -0.0755 [-0.1616, -0.0025]
classifier | 3 | 2.6875 [1.0000, 4.3750] | 0.4848 [0.2774, 0.7063] | 0.5136 [0.3165, 0.7155] | -0.0287 [-0.1103, 0.0309]

## writing (26)

Policy | Pro calls | Cost units | Quality | Matched random | Difference
---|---:|---:|---:|---:|---:
cheap | 0 | 1.0000 [1.0000, 1.0000] | 0.3610 [0.2230, 0.4959] | 0.3610 [0.2230, 0.4959] | 0.0000 [0.0000, 0.0000]
premium | 26 | 10.0000 [10.0000, 10.0000] | 0.4017 [0.2515, 0.5514] | 0.4017 [0.2515, 0.5514] | 0.0000 [0.0000, 0.0000]
rules | 19 | 7.5769 [6.1923, 8.9615] | 0.3863 [0.2414, 0.5301] | 0.3907 [0.2619, 0.5179] | -0.0044 [-0.0546, 0.0390]
classifier | 4 | 2.3846 [1.3462, 3.7692] | 0.3618 [0.2226, 0.5033] | 0.3672 [0.2316, 0.4941] | -0.0054 [-0.0758, 0.0540]
