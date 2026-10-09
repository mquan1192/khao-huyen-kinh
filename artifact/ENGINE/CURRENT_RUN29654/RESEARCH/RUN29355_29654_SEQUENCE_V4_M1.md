# LR-M M1 — nested model selection

V4 separates inner model selection from outer performance estimation. This reduces selection bias from choosing a model and reporting its performance on the same folds. Dataset-type-specific metrics remain explicit: scalar forecasts use MAE/RMSE; set-membership models can use binary Brier/log-loss when probabilities are actually produced and calibrated. Ranking scores are not probabilities.
