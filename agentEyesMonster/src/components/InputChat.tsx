import React, { Component } from "react";
import { useState } from "react";

const ChatInput = () => {
  const [message, setMessage] = useState("");

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setMessage(e.target.value);
  };


  return (
    <>
      <input
        type="text"
        name="message"
        id=""
        value={message}
        onChange={handleChange}
      />
    </>
  );
};