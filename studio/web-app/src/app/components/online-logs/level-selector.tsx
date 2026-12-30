import React, { FunctionComponent, useMemo } from 'react';
import { styled } from '@mui/material/styles';
import TextField, { StandardTextFieldProps } from '@mui/material/TextField';
import MenuItem from '@mui/material/MenuItem';

import { Level, levels, getLevelStyle, findLevelByValue, getLevelById } from './levels';

type LevelSelectorProps = Omit<StandardTextFieldProps, 'children' | 'onChange' | 'value'> & { label: string, value: number, onChange: (value: number) => void };

const LevelField = styled(TextField, { shouldForwardProp: (prop) => prop !== 'level' })<{ level: Level }>(({ theme, level }) => ({
  '& .MuiSelect-select': getLevelStyle(theme, level),
}));

const LevelSelector: FunctionComponent<LevelSelectorProps> = ({ value, onChange, ...props }) => {
  // seems that TextField with Select can only handle string value
  const level = useMemo(() => findLevelByValue(value), [value]);

  const handleChange = (event: React.ChangeEvent<HTMLInputElement>) => {
    onChange(levelIdToValue(event.target.value));
  };

  return (
    <LevelField {...props} select level={level} value={level ? level.id : ''} onChange={handleChange}>
      <MenuItem value={null}>{'-'}</MenuItem>

      {levels.map(level => (
        <MenuItem key={level.id} value={level.id} sx={(theme) => getLevelStyle(theme, level)}>{level.id.toUpperCase()}</MenuItem>
      ))}

    </LevelField>
  );
};

export default LevelSelector;

function levelIdToValue(id: string) {
  if (!id) {
    return null;
  }

  const level = getLevelById(id);
  return level.value;
}
