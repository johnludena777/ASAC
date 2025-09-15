import React from "react";
import { useState, useEffect } from 'react';
import LinearProgress from '@mui/material/LinearProgress';
import Typography from '@mui/material/Typography';
import Box from '@mui/material/Box';

function LinearProgressWithLabel(props) {
  return (
    <Box sx={{ display: 'flex', alignItems: 'center' }}>
      <Box sx={{ width: '100%', mr: 1 }}>
        <LinearProgress sx={{
          background: '#fff'
          }} variant="determinate" {...props} />
      </Box>
      <Box sx={{ minWidth: 35, }}>
        <Typography variant="body2" sx={{
          color: '#fff'
        }}>{`${Math.round(
          props.value,
        )}%`}</Typography>
      </Box>
    </Box>
  );
}

export function ProgressBar({ difference }) {
    const [progress, setProgress] = useState(0);
  useEffect(() => {
    const timer = setInterval(() => {
      setProgress((prevProgress) => (prevProgress >= 100 ? difference : prevProgress + difference));
    }, 800);
    return () => {
      clearInterval(timer);
    };
  }, []);

  return (
    <Box sx={{ width: '400px' }}>
      <LinearProgressWithLabel value={progress} />
    </Box>
  );
}
