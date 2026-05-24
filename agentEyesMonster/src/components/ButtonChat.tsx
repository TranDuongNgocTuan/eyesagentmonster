import './chats.css'
import { sendPrompt } from '../services/fetchApi';

interface ButtonChatProps {
  label: string;
  value?: string;
}

const ButtonChat = ({ label, value }: ButtonChatProps) => {

  async function handleClick() {
    try {
      const result = await sendPrompt(value);
      console.log(result);
    } catch (error) {
      console.error(error);
    }
  }

  return (
    <button onClick={handleClick} className="chat-input button">
      {label}
    </button>
  );
};

export default ButtonChat;